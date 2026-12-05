use super::{flat, layers, status};
use crate::{
    Theme,
    tokens::{geometry, space, text},
};
use egui::{Key, Modifiers, Response, RichText, Ui, vec2};

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CalendarDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl CalendarDate {
    #[must_use]
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if !(1..=9999).contains(&year)
            || !(1..=12).contains(&month)
            || day == 0
            || day > days_in_month(year, month)
        {
            return None;
        }
        Some(Self { year, month, day })
    }

    #[must_use]
    pub fn parse_iso(value: &str) -> Option<Self> {
        let b = value.as_bytes();
        if b.len() != 10
            || b[4] != b'-'
            || b[7] != b'-'
            || b.iter()
                .enumerate()
                .any(|(i, c)| i != 4 && i != 7 && !c.is_ascii_digit())
        {
            return None;
        }
        Self::new(
            value[0..4].parse().ok()?,
            value[5..7].parse().ok()?,
            value[8..10].parse().ok()?,
        )
    }

    #[must_use]
    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    #[must_use]
    pub fn weekday(self) -> u8 {
        (self.day_index() + 4).rem_euclid(7) as u8
    }

    #[must_use]
    pub fn day_index(self) -> i32 {
        let year = self.year - i32::from(self.month <= 2);
        let era = year.div_euclid(400);
        let within = year - era * 400;
        let mp = i32::from(self.month) + if self.month > 2 { -3 } else { 9 };
        let day_of_year = (153 * mp + 2) / 5 + i32::from(self.day) - 1;
        let day_of_era = within * 365 + within / 4 - within / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }

    #[must_use]
    pub fn from_day_index(index: i32) -> Option<Self> {
        if !(-719_162..=2_932_896).contains(&index) {
            return None;
        }
        let day = index.checked_add(719_468)?;
        let era = day.div_euclid(146_097);
        let within = day - era * 146_097;
        let year_of_era = (within - within / 1460 + within / 36_524 - within / 146_096) / 365;
        let mut year = year_of_era + era * 400;
        let day_of_year = within - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_part = (5 * day_of_year + 2) / 153;
        let d = day_of_year - (153 * month_part + 2) / 5 + 1;
        let month = month_part + if month_part < 10 { 3 } else { -9 };
        year += i32::from(month <= 2);
        Self::new(year, month as u8, d as u8)
    }

    #[must_use]
    pub fn add_days(self, delta: i32) -> Option<Self> {
        Self::from_day_index(self.day_index().checked_add(delta)?)
    }

    #[must_use]
    pub fn shift_months(self, delta: i32) -> Option<Self> {
        let month_number = (self.year - 1) * 12 + i32::from(self.month) - 1;
        let next = month_number.checked_add(delta)?;
        if !(0..9999 * 12).contains(&next) {
            return None;
        }
        let year = next / 12 + 1;
        let month = (next % 12 + 1) as u8;
        Self::new(year, month, self.day.min(days_in_month(year, month)))
    }

    #[must_use]
    pub fn start_of_month(self) -> Self {
        Self { day: 1, ..self }
    }
}

#[must_use]
pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

#[must_use]
pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => 0,
    }
}

#[must_use]
pub fn calendar_week_number(date: CalendarDate) -> u8 {
    let monday_offset = (i32::from(date.weekday()) + 6) % 7;
    let thursday = date.add_days(3 - monday_offset).unwrap_or(date);
    let jan_4 = CalendarDate::new(thursday.year, 1, 4).expect("Jan 4");
    let start = jan_4.day_index() - ((i32::from(jan_4.weekday()) + 6) % 7);
    ((date.day_index() - monday_offset - start) / 7 + 1) as u8
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateRange {
    pub start: CalendarDate,
    pub end: CalendarDate,
}
impl DateRange {
    pub fn new(a: CalendarDate, b: CalendarDate) -> Self {
        Self {
            start: a.min(b),
            end: a.max(b),
        }
    }
    pub fn inclusive_days(self) -> u32 {
        (self.end.day_index() - self.start.day_index() + 1) as u32
    }
    pub fn contains(self, d: CalendarDate) -> bool {
        d >= self.start && d <= self.end
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarMode {
    Single,
    Range,
}
#[derive(Clone, Debug)]
pub struct CalendarState {
    pub month: CalendarDate,
    pub selected: Option<DateRange>,
    pub anchor: Option<CalendarDate>,
}
impl CalendarState {
    pub fn new(month: CalendarDate) -> Self {
        Self {
            month: month.start_of_month(),
            selected: None,
            anchor: None,
        }
    }
    pub fn pick(&mut self, d: CalendarDate, mode: CalendarMode) -> Option<DateRange> {
        let selected = if mode == CalendarMode::Single {
            DateRange::new(d, d)
        } else if let Some(start) = self.anchor.take() {
            DateRange::new(start, d)
        } else {
            self.anchor = Some(d);
            return None;
        };
        self.selected = Some(selected);
        Some(selected)
    }
}
pub struct CalendarLabels<'a> {
    pub previous: &'a str,
    pub next: &'a str,
    pub open: &'a str,
    pub weekdays: [&'a str; 7],
}
pub fn month_cells(month: CalendarDate) -> [Option<CalendarDate>; 42] {
    let first = month.start_of_month();
    let start = first.day_index() - i32::from(first.weekday());
    std::array::from_fn(|i| {
        CalendarDate::from_day_index(start + i as i32)
            .filter(|d| d.month == first.month && d.year == first.year)
    })
}
pub fn calendar(
    ui: &mut Ui,
    state: &mut CalendarState,
    mode: CalendarMode,
    bounds: Option<DateRange>,
    labels: &CalendarLabels<'_>,
) -> Option<DateRange> {
    let theme = Theme::from_ui(ui);
    ui.horizontal_wrapped(|ui| {
        if flat::action(ui, labels.previous, theme).clicked()
            && let Some(m) = state.month.shift_months(-1)
        {
            state.month = m;
        }
        ui.label(
            RichText::new(format!("{:04}.{:02}", state.month.year, state.month.month)).strong(),
        );
        if flat::action(ui, labels.next, theme).clicked()
            && let Some(m) = state.month.shift_months(1)
        {
            state.month = m;
        }
    });
    let gap = space::XS;
    let width = ((ui.available_width() - 6.0 * gap) / 7.0).max(1.0);
    let cell = width.min(geometry::ROW_HEIGHT);
    let mut chosen = None;
    egui::Grid::new(ui.scope_id().with("calendar-grid"))
        .num_columns(7)
        .spacing(vec2(gap, gap))
        .show(ui, |ui| {
            for label in labels.weekdays {
                ui.allocate_ui_with_layout(
                    vec2(width, space::LG),
                    egui::Layout::top_down(egui::Align::Center),
                    |ui| {
                        ui.label(RichText::new(label).size(text::CAPTION).color(theme.muted));
                    },
                );
            }
            ui.end_row();
            for (i, date) in month_cells(state.month).iter().enumerate() {
                ui.push_id(i, |ui| {
                    if let Some(date) = date {
                        let enabled = bounds.is_none_or(|b| b.contains(*date));
                        let selected = state.anchor == Some(*date)
                            || state.selected.is_some_and(|r| r.contains(*date));
                        let response = ui
                            .add_enabled_ui(enabled, |ui| {
                                flat::selection_tile(
                                    ui,
                                    vec2(width, cell),
                                    selected,
                                    date.day.to_string(),
                                    theme,
                                )
                            })
                            .inner;
                        response.widget_info(|| {
                            egui::WidgetInfo::selected(
                                egui::Role::Button,
                                enabled,
                                selected,
                                date.iso(),
                            )
                        });
                        if response.clicked() && enabled {
                            chosen = Some(*date);
                        }
                    } else {
                        ui.allocate_exact_size(vec2(width, cell), egui::Sense::hover());
                    }
                });
                if i % 7 == 6 {
                    ui.end_row();
                }
            }
        });
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        state.anchor = None;
    }
    chosen.and_then(|d| state.pick(d, mode))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TimeParts {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}
impl TimeParts {
    pub fn new(hour: u8, minute: u8, second: u8) -> Option<Self> {
        (hour < 24 && minute < 60 && second < 60).then_some(Self {
            hour,
            minute,
            second,
        })
    }
    pub fn parse_iso(s: &str) -> Option<Self> {
        let mut parts = s.split(':');
        let h = parts.next()?;
        let m = parts.next()?;
        let sec = parts.next().unwrap_or("00");
        if parts.next().is_some()
            || [h, m, sec]
                .iter()
                .any(|s| s.len() != 2 || !s.bytes().all(|b| b.is_ascii_digit()))
        {
            return None;
        }
        Self::new(h.parse().ok()?, m.parse().ok()?, sec.parse().ok()?)
    }
    pub fn iso(self, seconds: bool) -> String {
        if seconds {
            format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
        } else {
            format!("{:02}:{:02}", self.hour, self.minute)
        }
    }
    pub fn step_minutes(self, delta: i32) -> Self {
        let min = (i64::from(self.hour) * 60 + i64::from(self.minute) + i64::from(delta))
            .rem_euclid(1440);
        Self {
            hour: (min / 60) as u8,
            minute: (min % 60) as u8,
            second: self.second,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DateTimeValue {
    pub date: CalendarDate,
    pub time: TimeParts,
}
impl DateTimeValue {
    pub fn parse_iso(s: &str) -> Option<Self> {
        let (d, t) = s.split_once('T')?;
        Some(Self {
            date: CalendarDate::parse_iso(d)?,
            time: TimeParts::parse_iso(t)?,
        })
    }
    pub fn iso(self, seconds: bool) -> String {
        format!("{}T{}", self.date.iso(), self.time.iso(seconds))
    }
}
#[derive(Clone, Debug, Default)]
pub struct Draft<T> {
    pub text: String,
    pub value: Option<T>,
}
impl<T> Draft<T> {
    pub fn new(value: T, format: impl FnOnce(&T) -> String) -> Self {
        Self {
            text: format(&value),
            value: Some(value),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Commit {
    #[default]
    Unchanged,
    Changed,
    Cleared,
    Invalid,
}
pub fn commit_draft<T: Copy + PartialEq>(
    draft: &mut Draft<T>,
    parse: impl FnOnce(&str) -> Option<T>,
) -> Commit {
    if draft.text.trim().is_empty() {
        return if draft.value.take().is_some() {
            Commit::Cleared
        } else {
            Commit::Unchanged
        };
    }
    let Some(value) = parse(draft.text.trim()) else {
        return Commit::Invalid;
    };
    if draft.value == Some(value) {
        Commit::Unchanged
    } else {
        draft.value = Some(value);
        Commit::Changed
    }
}
fn edit<T: Copy + PartialEq>(
    ui: &mut Ui,
    draft: &mut Draft<T>,
    hint: &str,
    invalid: &str,
    parse: impl Fn(&str) -> Option<T>,
) -> (Response, Commit) {
    let theme = Theme::from_ui(ui);
    let r = ui.add(
        flat::singleline(&mut draft.text, theme)
            .hint_text(hint)
            .desired_width(ui.available_width()),
    );
    let submitted = r.lost_focus()
        || r.has_focus() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
    let result = if submitted {
        commit_draft(draft, &parse)
    } else {
        Commit::Unchanged
    };
    if !draft.text.trim().is_empty() && parse(draft.text.trim()).is_none() {
        status::field_status(ui, status::Tone::Warning, invalid);
    }
    (r, result)
}
#[allow(clippy::too_many_arguments)]
pub fn date_input(
    ui: &mut Ui,
    id: &str,
    draft: &mut Draft<CalendarDate>,
    calendar_state: &mut CalendarState,
    open: &mut bool,
    labels: &CalendarLabels<'_>,
    hint: &str,
    invalid: &str,
) -> Commit {
    let (response, mut result) = edit(ui, draft, hint, invalid, CalendarDate::parse_iso);
    let theme = Theme::from_ui(ui);
    if flat::action(ui, labels.open, theme).clicked() || response.secondary_clicked() {
        *open = !*open;
    }
    if let Some(chosen) = layers::popover(ui, id, &response, open, hint, 280.0, |ui| {
        calendar(ui, calendar_state, CalendarMode::Single, None, labels)
    })
    .flatten()
    {
        draft.value = Some(chosen.start);
        draft.text = chosen.start.iso();
        result = Commit::Changed;
        *open = false;
    }
    result
}
pub fn date_range_input(
    ui: &mut Ui,
    id: &str,
    state: &mut CalendarState,
    open: &mut bool,
    labels: &CalendarLabels<'_>,
    label: &str,
) -> Option<DateRange> {
    let t = Theme::from_ui(ui);
    let current = state
        .selected
        .map(|r| format!("{} – {}", r.start.iso(), r.end.iso()))
        .unwrap_or_else(|| label.to_owned());
    let trigger = flat::action(ui, current, t);
    if trigger.clicked() {
        *open = !*open;
    }
    let picked = layers::popover(ui, id, &trigger, open, label, 280.0, |ui| {
        calendar(ui, state, CalendarMode::Range, None, labels)
    })
    .flatten();
    if picked.is_some() {
        *open = false;
        trigger.request_focus();
    }
    picked
}
pub fn time_input(
    ui: &mut Ui,
    draft: &mut Draft<TimeParts>,
    hint: &str,
    invalid: &str,
    bounds: Option<(TimeParts, TimeParts)>,
) -> Commit {
    let parse = |s: &str| {
        TimeParts::parse_iso(s).filter(|t| bounds.is_none_or(|(min, max)| *t >= min && *t <= max))
    };
    let (r, result) = edit(ui, draft, hint, invalid, parse);
    if r.has_focus() {
        let step = if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp)) {
            1
        } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) {
            -1
        } else {
            0
        };
        if step != 0
            && let Some(value) = draft.value
        {
            let next = value.step_minutes(step);
            if bounds.is_none_or(|(min, max)| next >= min && next <= max) {
                draft.value = Some(next);
                draft.text = next.iso(value.second != 0);
                return Commit::Changed;
            }
        }
    }
    result
}
pub fn date_time_input(
    ui: &mut Ui,
    draft: &mut Draft<DateTimeValue>,
    hint: &str,
    invalid: &str,
) -> Commit {
    edit(ui, draft, hint, invalid, DateTimeValue::parse_iso).1
}
pub fn timer_text(elapsed_ms: u64) -> String {
    let sec = elapsed_ms / 1000;
    format!("{:02}:{:02}:{:02}", sec / 3600, (sec / 60) % 60, sec % 60)
}
pub fn timer(ui: &mut Ui, elapsed_ms: u64, running: bool) -> Response {
    if running {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(1000 - elapsed_ms % 1000));
    }
    ui.label(
        RichText::new(timer_text(elapsed_ms))
            .monospace()
            .size(text::DISPLAY),
    )
}
pub fn timestamp_text(unix_seconds: i64) -> Option<String> {
    let day = i32::try_from(unix_seconds.div_euclid(86400)).ok()?;
    let date = CalendarDate::from_day_index(day)?;
    let sec = unix_seconds.rem_euclid(86400);
    Some(format!(
        "{} {:02}:{:02}:{:02} UTC",
        date.iso(),
        sec / 3600,
        (sec / 60) % 60,
        sec % 60
    ))
}
pub fn timestamp(ui: &mut Ui, unix_seconds: i64) -> Option<Response> {
    timestamp_text(unix_seconds).map(|value| {
        ui.label(
            RichText::new(value)
                .size(text::CAPTION)
                .color(Theme::from_ui(ui).muted),
        )
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gregorian_range_and_invalid_draft() {
        assert!(CalendarDate::parse_iso("2024-02-29").is_some());
        assert!(CalendarDate::parse_iso("2023-02-29").is_none());
        let day = CalendarDate::new(2024, 2, 29).unwrap();
        let mut draft = Draft::new(day, |d| d.iso());
        draft.text = "bad".into();
        assert_eq!(
            commit_draft(&mut draft, CalendarDate::parse_iso),
            Commit::Invalid
        );
        assert_eq!(draft.value, Some(day));
        let mut calendar = CalendarState::new(day);
        assert!(calendar.pick(day, CalendarMode::Range).is_none());
        assert_eq!(
            calendar
                .pick(day.add_days(-3).unwrap(), CalendarMode::Range)
                .unwrap()
                .inclusive_days(),
            4
        );
        assert_eq!(month_cells(day).iter().flatten().count(), 29);
    }
    #[test]
    fn clock_units_and_timestamp_are_distinct() {
        assert_eq!(
            TimeParts::parse_iso("23:59")
                .unwrap()
                .step_minutes(1)
                .iso(false),
            "00:00"
        );
        assert!(TimeParts::parse_iso("24:00").is_none());
        assert_eq!(timer_text(3600000), "01:00:00");
        assert_eq!(
            timestamp_text(0).as_deref(),
            Some("1970-01-01 00:00:00 UTC")
        );
    }
}
