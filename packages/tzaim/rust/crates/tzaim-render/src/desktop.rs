use crate::{CpuPainter, MAX_SIDE};
use std::{num::NonZeroU32, rc::Rc, time::Instant};
use winit::{application::ApplicationHandler, event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop}, window::{Window, WindowId}};

struct State {
    window: Rc<Window>,
    surface: softbuffer::Surface<Rc<Window>, Rc<Window>>,
    input: egui_winit::State,
}
struct Host<F> {
    ctx: egui::Context,
    painter: CpuPainter,
    state: Option<State>,
    title: String,
    ui: F,
    deadline: Option<Instant>,
    error: Option<String>,
}
impl<F: FnMut(&mut egui::Ui)> Host<F> {
    fn fail(&mut self, event_loop: &ActiveEventLoop, error: impl std::fmt::Display) {
        self.error = Some(error.to_string());
        event_loop.exit();
    }
    fn draw(&mut self, event_loop: &ActiveEventLoop) -> Result<(),String> {
        let Some(state)=&mut self.state else {return Ok(());};
        let size=state.window.inner_size();
        let (Some(w),Some(h))=(NonZeroU32::new(size.width),NonZeroU32::new(size.height)) else {return Ok(());};
        if size.width as usize>MAX_SIDE || size.height as usize>MAX_SIDE || u64::from(size.width)*u64::from(size.height)>16_777_216 {
            return Err("CPU surface exceeds pilot size budget".into());
        }
        let mut info=egui::ViewportInfo::default();
        egui_winit::update_viewport_info(&mut info,&self.ctx,&state.window,false);
        state.input.egui_input_mut().viewports.insert(egui::ViewportId::ROOT,info);
        let input=state.input.take_egui_input(&state.window);
        let output=self.ctx.run_ui(input,&mut self.ui);
        state.input.handle_platform_output_with_event_loop(&state.window,event_loop,output.platform_output);
        let jobs=self.ctx.tessellate(output.shapes,output.pixels_per_point);
        state.surface.resize(w,h).map_err(|e|e.to_string())?;
        let mut buffer=state.surface.buffer_mut().map_err(|e|e.to_string())?;
        self.painter.paint(&mut buffer,[size.width as usize,size.height as usize],
            self.ctx.style().visuals.panel_fill,&jobs,&output.textures_delta,output.pixels_per_point).map_err(|e|e.to_string())?;
        state.window.pre_present_notify();
        buffer.present().map_err(|e|e.to_string())?;
        if let Some(root)=output.viewport_output.get(&egui::ViewportId::ROOT) {
            for command in &root.commands {
                match command {
                    egui::ViewportCommand::Close=>event_loop.exit(),
                    egui::ViewportCommand::Title(title)=>state.window.set_title(title),
                    egui::ViewportCommand::Maximized(value)=>state.window.set_maximized(*value),
                    egui::ViewportCommand::Minimized(value)=>state.window.set_minimized(*value),
                    egui::ViewportCommand::Fullscreen(value)=>state.window.set_fullscreen(value.then_some(winit::window::Fullscreen::Borderless(None))),
                    egui::ViewportCommand::StartDrag=>{let _=state.window.drag_window();}
                    _=>{}
                }
            }
            if let Some(next)=Instant::now().checked_add(root.repaint_delay) {
                self.deadline=Some(self.deadline.map_or(next,|before|before.min(next)));
            }
        }
        Ok(())
    }
}
impl<F: FnMut(&mut egui::Ui)> ApplicationHandler<Instant> for Host<F> {
    fn resumed(&mut self, event_loop:&ActiveEventLoop) {
        if self.state.is_some(){return;}
        let result=(|| -> Result<State,String>{
            let window=Rc::new(event_loop.create_window(Window::default_attributes()
                .with_title(&self.title)
                .with_inner_size(winit::dpi::LogicalSize::new(720.0,540.0))).map_err(|e|e.to_string())?);
            let context=softbuffer::Context::new(window.clone()).map_err(|e|e.to_string())?;
            let surface=softbuffer::Surface::new(&context,window.clone()).map_err(|e|e.to_string())?;
            let input=egui_winit::State::new(self.ctx.clone(),egui::ViewportId::ROOT,&*window,
                Some(window.scale_factor() as f32),window.theme(),Some(MAX_SIDE));
            Ok(State{window,surface,input})
        })();
        match result {
            Ok(state)=>{state.window.request_redraw();self.state=Some(state);}
            Err(error)=>self.fail(event_loop,error),
        }
    }
    fn user_event(&mut self,_:&ActiveEventLoop,when:Instant) {
        self.deadline=Some(self.deadline.map_or(when,|old|old.min(when)));
    }
    fn window_event(&mut self,event_loop:&ActiveEventLoop,id:WindowId,event:WindowEvent) {
        let Some(state)=&mut self.state else {return;};
        if state.window.id()!=id{return;}
        let response=state.input.on_window_event(&state.window,&event);
        if response.repaint {state.window.request_redraw();}
        match event {
            WindowEvent::CloseRequested=>event_loop.exit(),
            WindowEvent::RedrawRequested=>{
                self.deadline=None;
                if let Err(error)=self.draw(event_loop){self.fail(event_loop,error);}
            }
            WindowEvent::Resized(_)|WindowEvent::ScaleFactorChanged{..}=>state.window.request_redraw(),
            _=>{}
        }
    }
    fn about_to_wait(&mut self,event_loop:&ActiveEventLoop) {
        if let Some(when)=self.deadline {
            if when<=Instant::now(){
                self.deadline=None;
                if let Some(state)=&self.state {state.window.request_redraw();}
                event_loop.set_control_flow(ControlFlow::Wait);
            } else {
                event_loop.set_control_flow(ControlFlow::WaitUntil(when));
            }
        } else {event_loop.set_control_flow(ControlFlow::Wait);}
    }
}
pub fn run_cpu(title: &str, ui: impl FnMut(&mut egui::Ui)) -> Result<(),String> {
    let event_loop=EventLoop::<Instant>::with_user_event().build().map_err(|e|e.to_string())?;
    let ctx=egui::Context::default();
    let proxy=event_loop.create_proxy();
    ctx.set_request_repaint_callback(move |info| {
        if let Some(when)=Instant::now().checked_add(info.delay) {let _=proxy.send_event(when);}
    });
    let mut host=Host{ctx,painter:CpuPainter::default(),state:None,title:title.into(),ui,deadline:None,error:None};
    event_loop.run_app(&mut host).map_err(|e|e.to_string())?;
    host.error.map_or(Ok(()),Err)
}
