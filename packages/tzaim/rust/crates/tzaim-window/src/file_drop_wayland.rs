use super::DropFrame;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::os::fd::AsFd;
use std::os::unix::{ffi::OsStringExt, net::UnixStream};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;
use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum,
    backend::{Backend, ObjectId},
    protocol::{
        wl_data_device, wl_data_device_manager, wl_data_offer, wl_registry, wl_seat, wl_surface,
    },
};

const MIME: &str = "text/uri-list";
const MAX_BYTES: usize = 1024 * 1024;
const MAX_PATHS: usize = 4096;
type Action = wl_data_device_manager::DndAction;

fn decode_uri(line: &[u8]) -> Option<PathBuf> {
    let (scheme, rest) = line.split_at(line.iter().position(|&byte| byte == b':')?);
    if !scheme.eq_ignore_ascii_case(b"file") {
        return None;
    }
    let rest = &rest[1..];
    let path = if let Some(rest) = rest.strip_prefix(b"//") {
        let slash = rest.iter().position(|&byte| byte == b'/')?;
        if slash != 0 && !rest[..slash].eq_ignore_ascii_case(b"localhost") {
            return None;
        }
        &rest[slash..]
    } else if rest.starts_with(b"/") {
        rest
    } else {
        return None;
    };
    let mut bytes = Vec::new();
    let mut input = path.iter().copied().peekable();
    while let Some(byte) = input.next() {
        if matches!(byte, b'?' | b'#') {
            break;
        }
        let value = if byte == b'%' {
            let hi = char::from(input.next()?).to_digit(16)?;
            let lo = char::from(input.next()?).to_digit(16)?;
            (hi * 16 + lo) as u8
        } else {
            byte
        };
        if value == 0 {
            return None;
        }
        bytes.push(value);
    }
    if !bytes.starts_with(b"/") {
        return None;
    }
    Some(PathBuf::from(std::ffi::OsString::from_vec(bytes)))
}

fn parse_list(bytes: &[u8]) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    bytes
        .split(|&b| b == b'\n')
        .filter_map(|line| decode_uri(line.trim_ascii()))
        .filter(|path| seen.insert(path.clone()))
        .take(MAX_PATHS)
        .collect()
}

struct Offer {
    proxy: wl_data_offer::WlDataOffer,
    files: bool,
    copy: bool,
}
struct Pending {
    offer: ObjectId,
    reply: mpsc::Receiver<Vec<PathBuf>>,
}
struct Seat {
    proxy: wl_seat::WlSeat,
    device: Option<wl_data_device::WlDataDevice>,
}
struct State {
    target: ObjectId,
    manager: Option<wl_data_device_manager::WlDataDeviceManager>,
    seats: HashMap<u32, Seat>,
    offers: HashMap<ObjectId, Offer>,
    active: HashMap<ObjectId, ObjectId>,
    pending: Vec<Pending>,
}

impl State {
    fn bind_devices(&mut self, qh: &QueueHandle<Self>) {
        let Some(manager) = &self.manager else {
            return;
        };
        for seat in self.seats.values_mut() {
            if seat.device.is_none() {
                seat.device = Some(manager.get_data_device(&seat.proxy, qh, ()));
            }
        }
    }

    fn discard(&mut self, id: &ObjectId, finish: bool) {
        if let Some(offer) = self.offers.remove(id) {
            if finish && offer.copy && offer.proxy.version() >= 3 {
                offer.proxy.finish();
            }
            offer.proxy.destroy();
        }
    }

    fn leave(&mut self, device: &ObjectId) {
        if let Some(id) = self.active.remove(device) {
            self.discard(&id, false);
        }
    }

    fn receive(&mut self, device: &ObjectId) {
        let Some(id) = self.active.remove(device) else {
            return;
        };
        let Some(offer) = self.offers.get(&id) else {
            return;
        };
        let Ok((reader, writer)) = UnixStream::pair() else {
            self.discard(&id, false);
            return;
        };
        offer.proxy.receive(MIME.to_owned(), writer.as_fd());
        drop(writer);
        let (tx, reply) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = reader.set_read_timeout(Some(Duration::from_secs(2)));
            let mut bytes = Vec::new();
            let paths = if reader
                .take((MAX_BYTES + 1) as u64)
                .read_to_end(&mut bytes)
                .is_ok()
                && bytes.len() <= MAX_BYTES
            {
                parse_list(&bytes)
            } else {
                Vec::new()
            };
            let _ = tx.send(paths);
        });
        self.pending.push(Pending { offer: id, reply });
    }

    fn complete(&mut self) -> DropFrame {
        let mut frame = DropFrame {
            paths: Vec::new(),
            hovering: !self.active.is_empty(),
        };
        let mut i = 0;
        while i < self.pending.len() {
            match self.pending[i].reply.try_recv() {
                Ok(paths) => {
                    let pending = self.pending.swap_remove(i);
                    let copy = self
                        .offers
                        .get(&pending.offer)
                        .is_some_and(|offer| offer.copy);
                    self.discard(&pending.offer, true);
                    if copy {
                        frame.paths.extend(paths);
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    let pending = self.pending.swap_remove(i);
                    self.discard(&pending.offer, false);
                }
                Err(mpsc::TryRecvError::Empty) => i += 1,
            }
        }
        frame
    }

    fn release_seat(&mut self, name: u32) {
        if let Some(seat) = self.seats.remove(&name) {
            if let Some(device) = seat.device {
                self.leave(&device.id());
                if device.version() >= 2 {
                    device.release();
                }
            }
            if seat.proxy.version() >= 5 {
                seat.proxy.release();
            }
        }
    }
}

impl Dispatch<wl_registry::WlRegistry, ()> for State {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        match event {
            wl_registry::Event::Global {
                name,
                interface,
                version,
            } => {
                if interface == "wl_data_device_manager" && version >= 3 && state.manager.is_none()
                {
                    state.manager = Some(registry.bind(name, 3, qh, ()));
                } else if interface == "wl_seat" && version >= 5 {
                    let proxy = registry.bind(name, 5, qh, ());
                    state.seats.insert(
                        name,
                        Seat {
                            proxy,
                            device: None,
                        },
                    );
                }
                state.bind_devices(qh);
            }
            wl_registry::Event::GlobalRemove { name } => state.release_seat(name),
            _ => {}
        }
    }
}

wayland_client::delegate_noop!(State: ignore wl_seat::WlSeat);
wayland_client::delegate_noop!(State: ignore wl_data_device_manager::WlDataDeviceManager);

impl Dispatch<wl_data_offer::WlDataOffer, ()> for State {
    fn event(
        state: &mut Self,
        proxy: &wl_data_offer::WlDataOffer,
        event: wl_data_offer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let Some(offer) = state.offers.get_mut(&proxy.id()) {
            match event {
                wl_data_offer::Event::Offer { mime_type } => offer.files |= mime_type == MIME,
                wl_data_offer::Event::Action { dnd_action } => {
                    offer.copy = dnd_action == WEnum::Value(Action::Copy)
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<wl_data_device::WlDataDevice, ()> for State {
    wayland_client::event_created_child!(State, wl_data_device::WlDataDevice, [0 => (wl_data_offer::WlDataOffer, ())]);

    fn event(
        state: &mut Self,
        device: &wl_data_device::WlDataDevice,
        event: wl_data_device::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wl_data_device::Event::DataOffer { id } => {
                state.offers.insert(
                    id.id(),
                    Offer {
                        proxy: id,
                        files: false,
                        copy: false,
                    },
                );
            }
            wl_data_device::Event::Enter {
                serial,
                surface,
                id: Some(offer),
                ..
            } => {
                state.leave(&device.id());
                let local = surface.id() == state.target
                    && state.offers.get(&offer.id()).is_some_and(|meta| meta.files);
                if local {
                    offer.accept(serial, Some(MIME.to_owned()));
                    offer.set_actions(Action::Copy, Action::Copy);
                    state.active.insert(device.id(), offer.id());
                } else {
                    offer.accept(serial, None);
                    state.discard(&offer.id(), false);
                }
            }
            wl_data_device::Event::Leave => state.leave(&device.id()),
            wl_data_device::Event::Drop => state.receive(&device.id()),
            wl_data_device::Event::Selection { id: Some(offer) } => {
                state.discard(&offer.id(), false);
            }
            _ => {}
        }
    }
}

pub(super) struct Receiver {
    connection: Connection,
    queue: EventQueue<State>,
    state: State,
    _registry: wl_registry::WlRegistry,
}

impl Receiver {
    pub(super) unsafe fn attach(
        window: &(impl HasDisplayHandle + HasWindowHandle),
    ) -> Result<Option<Self>, String> {
        let kde = std::env::var("XDG_CURRENT_DESKTOP")
            .unwrap_or_default()
            .split(':')
            .any(|name| name.eq_ignore_ascii_case("KDE"));
        if !kde {
            return Ok(None);
        }
        let RawDisplayHandle::Wayland(display) =
            window.display_handle().map_err(|e| e.to_string())?.as_raw()
        else {
            return Ok(None);
        };
        let RawWindowHandle::Wayland(handle) =
            window.window_handle().map_err(|e| e.to_string())?.as_raw()
        else {
            return Ok(None);
        };
        let backend = unsafe { Backend::from_foreign_display(display.display.as_ptr().cast()) };
        let connection = Connection::from_backend(backend);
        let target = unsafe {
            ObjectId::from_ptr(
                wl_surface::WlSurface::interface(),
                handle.surface.as_ptr().cast(),
            )
        }
        .map_err(|e| e.to_string())?;
        let mut queue = connection.new_event_queue();
        let registry = connection.display().get_registry(&queue.handle(), ());
        let mut state = State {
            target,
            manager: None,
            seats: HashMap::new(),
            offers: HashMap::new(),
            active: HashMap::new(),
            pending: Vec::new(),
        };
        queue.roundtrip(&mut state).map_err(|e| e.to_string())?;
        connection.flush().map_err(|e| e.to_string())?;
        Ok(Some(Self {
            connection,
            queue,
            state,
            _registry: registry,
        }))
    }

    pub(super) fn poll(&mut self) -> Result<DropFrame, String> {
        self.queue
            .dispatch_pending(&mut self.state)
            .map_err(|e| e.to_string())?;
        let frame = self.state.complete();
        self.connection.flush().map_err(|e| e.to_string())?;
        Ok(frame)
    }
}

impl Drop for Receiver {
    fn drop(&mut self) {
        let seats: Vec<_> = self.state.seats.keys().copied().collect();
        for seat in seats {
            self.state.release_seat(seat);
        }
        let offers: Vec<_> = self.state.offers.keys().cloned().collect();
        for offer in offers {
            self.state.discard(&offer, false);
        }
        let _ = self.connection.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::ffi::OsStrExt;
    #[test]
    fn local_paths_preserve_bytes_and_reject_remote_or_invalid_uris() {
        let paths = parse_list(b"# files\r\nfile:///tmp/a%20b.mp4\r\nfile://localhost/tmp/raw%FF\nfile:///tmp/a%20b.mp4\nfile://elsewhere/no\nhttps://elsewhere/no\nfile:///bad%00\nfile:///bad%XX");
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[0], PathBuf::from("/tmp/a b.mp4"));
        assert_eq!(paths[1].as_os_str().as_bytes(), b"/tmp/raw\xff");
    }
}
