//! The sheet that rises from the bottom: steps, tips and the kind of a set. Its text scrolls while
//! the sheet stays; only the handle (or a tap beside it) closes it.
use super::super::*;
use crate::theme::CardTone;
use min_ui_ux::widgets::handle_sheet;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SheetKind {
    Steps(usize),
    Tips(usize),
    /// Overview of a routine.
    Routine(usize),
    SetType(usize, usize),
}
/// What the finger holds on to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Grab {
    Handle,
    Body,
    Index,
}

impl ReppApp {
    pub(crate) fn open_sheet(&mut self, kind: SheetKind) {
        self.sheet_kind = Some(kind);
        self.sheet_rows.clear();
        self.sheet.open();
    }
    /// A finger went down: remembers what it holds.
    pub fn grab(&mut self, tag: Option<WidgetTag>, y: f32) {
        self.grab = None;
        if self.sheet.is_open() {
            self.grab = Some(if tag == self.sheet_handle { Grab::Handle } else { Grab::Body });
        } else if tag.is_some() && tag == self.index_tag {
            self.grab = Some(Grab::Index);
            self.index_to(y);
        }
    }
    pub fn grabbed(&self) -> Option<Grab> {
        self.grab
    }
    pub fn pull(&mut self, dy: f32, y: f32, dt: f32) {
        match self.grab {
            Some(Grab::Handle) => {
                self.sheet.pull(dy, self.sheet_size.0);
                self.sheet_speed = self.sheet_speed * 0.5 + dy / dt * 0.5;
            }
            Some(Grab::Body) => {
                self.sheet.scroll_by(dy, self.sheet_size.1, self.sheet_size.2);
                self.sheet_speed = self.sheet_speed * 0.5 + dy / dt * 0.5;
            }
            Some(Grab::Index) => self.index_to(y),
            None => {}
        }
    }
    pub fn let_go(&mut self, held_still: bool) {
        if held_still {
            self.sheet_speed = 0.0;
        }
        if self.grab == Some(Grab::Handle) {
            self.sheet.release(self.sheet_speed, self.sheet_size.0);
            self.sheet_speed = 0.0;
        }
        self.grab = None;
    }
    pub(crate) fn step_sheet(&mut self, dt: f32) -> bool {
        let mut moving = self.sheet.step(dt, false);
        if self.grab.is_none() && self.sheet_speed.abs() > 8.0 {
            self.sheet.scroll_by(self.sheet_speed * dt, self.sheet_size.1, self.sheet_size.2);
            self.sheet_speed *= (-5.2 * dt).exp();
            moving = true;
        }
        if !self.sheet.visible() {
            self.sheet_kind = None;
        }
        moving
    }

    pub(crate) fn build_sheet(&mut self, scene: &mut Scene, root: ElementId, w: f32, h: f32, tokens: &StyleTokens, input: &InteractionEngine) {
        let Some(kind) = self.sheet_kind else { return };
        let pal = theme::palette(self.data.dark_mode);
        let by_id = |id: usize| self.exercises.iter().find(|e| e.id == id);
        let (title, what, lines): (String, &'static str, Vec<String>) = match kind {
            SheetKind::Steps(id) => by_id(id).map(|e| (super::library::short_name(&e.name).to_string(), "Step", e.how_to.clone())).unwrap_or_default(),
            SheetKind::Tips(id) => by_id(id).map(|e| (super::library::short_name(&e.name).to_string(), "Tip", e.form_tips.clone())).unwrap_or_default(),
            SheetKind::Routine(i) => self
                .data
                .routines
                .get(i)
                .map(|r| (r.name.clone(), "Exercise", r.exercises.iter().map(|e| format!("{}   {} × {}", e.exercise_name, e.default_sets, e.default_reps)).collect()))
                .unwrap_or_default(),
            SheetKind::SetType(..) => (self.tr("Kind of set").to_string(), "", Vec::new()),
        };
        let set_type = matches!(kind, SheetKind::SetType(..));
        // the row nearest to the top of the text is the one being read
        let n = lines.len();
        let at = if self.sheet.scroll + self.sheet_size.2 >= self.sheet_size.1 - 2.0 && self.sheet.scroll > 1.0 { n.saturating_sub(1) } else { self.sheet_rows.iter().rposition(|r| *r <= self.sheet.scroll + 30.0).unwrap_or(0) };
        let sub = if set_type || n == 0 {
            String::new()
        } else if self.data.language == Language::Tamil {
            format!("{} {} / {}", self.tr(what), at + 1, n)
        } else {
            format!("{} {} of {}", what, at + 1, n)
        };
        let height = if set_type { 372.0 + self.safe_bottom } else { (h * 0.62).min(120.0 + self.sheet_size.1 + self.safe_bottom).max(260.0) };
        let (ht, bt, st) = (self.alloc_tag(AppAction::CloseSheet), self.alloc_tag(AppAction::Nothing), self.alloc_tag(AppAction::CloseSheet));
        self.sheet_handle = Some(ht);
        let (body, room) = handle_sheet(scene, Some(root), Rect::new(0.0, 0.0, w, h), height, &title, &sub, &self.sheet, tokens, ht, bt, st);
        let off = -self.sheet.scroll;
        let mut y = 8.0;
        if let SheetKind::SetType(ei, si) = kind {
            let now = self.active_workout.as_ref().and_then(|a| a.exercises.get(ei)?.sets.get(si)).map(|s| s.set_type);
            for (badge, label, col, t) in [("W", "Warmup", pal.warning, SetType::Warmup), ("N", "Normal", pal.accent, SetType::Normal), ("D", "Drop", pal.telemetry, SetType::Drop), ("F", "Failure", pal.danger_text, SetType::Failure)] {
                let tag = self.alloc_tag(AppAction::SelectSetType(ei, si, t));
                let on = now == Some(t);
                let row = theme::card(scene, Some(body), Rect::new(18.0, y + off, w - 36.0, 50.0), if on { CardTone::AccentTint(col) } else { CardTone::Nested }, 14.0, &pal);
                scene.set_interactive(row, tag, true);
                label_weighted(scene, Some(row), Rect::new(12.0, 0.0, 34.0, 50.0), badge, 3, 15.0, col, TextAlign::Center, VerticalAlign::Center);
                label_weighted(scene, Some(row), Rect::new(58.0, 0.0, w - 150.0, 50.0), self.tr(label), 3, 14.5, pal.text_primary, TextAlign::Left, VerticalAlign::Center);
                if on {
                    draw_nav_icon(scene, Some(row), Rect::new(w - 74.0, 16.0, 18.0, 18.0), NavIcon::Check, col, 2.2);
                }
                y += 56.0;
            }
            let tag = self.alloc_tag(AppAction::RemoveSet(ei, si));
            theme::destructive_btn(scene, Some(body), Rect::new(18.0, y + 6.0 + off, w - 36.0, 46.0), self.tr("Remove Set"), tag, &pal, input);
            y += 60.0;
        } else {
            let mut rows = Vec::with_capacity(n);
            for (i, l) in lines.iter().enumerate() {
                // the list numbers its steps already
                let l = l.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches(['.', ')']).trim_start();
                rows.push(y);
                let on = i == at;
                label_weighted(scene, Some(body), Rect::new(20.0, y + off, 26.0, 22.0), &(i + 1).to_string(), 3, 15.0, if on { pal.accent_text() } else { pal.text_muted }, TextAlign::Left, VerticalAlign::Center);
                y += wrapped_text(scene, Some(body), 48.0, y + off, w - 72.0, l, if on { 2 } else { 1 }, 15.0, 22.0, if on { pal.text_primary } else { pal.text_muted }).max(22.0) + 18.0;
            }
            self.sheet_rows = rows;
        }
        self.sheet_size = (height, y + self.safe_bottom + 12.0, room.h);
    }
}
