//! Card-list containers dispatched by the shell orientation (Task 2 R4):
//! `Vertical` keeps the existing stacked `ScrollArea::vertical` lists,
//! `Horizontal` renders the SAME cards in ONE non-wrapped row inside
//! `ScrollArea::both` (DT2-3). Cards may carry a rate/total row. Empty-state
//! labels stay inside the scroll container in both orientations;
//! creation/action/Restore rows are
//! rendered by `tabs.rs` before these methods run, so they stay outside
//! every container (R4).

use eframe::egui;

use super::super::app_state::AppState;
use super::super::timer_card::TimerCard;
use super::super::window_sizing::WindowOrientation;
use super::TabView;
use crate::persistence::StoredTimer;

/// Which stored list a card container renders; owns the per-list empty label.
#[derive(Clone, Copy)]
enum CardList {
    Active,
    Stopped,
}

impl CardList {
    fn empty_label(self) -> &'static str {
        match self {
            CardList::Active => "No active timers.",
            CardList::Stopped => "No stopped timers.",
        }
    }
}

impl<'a> TabView<'a> {
    pub(super) fn show_active_card_list(&mut self, ui: &mut egui::Ui) {
        self.show_card_list(ui, CardList::Active);
    }

    pub(super) fn show_stopped_card_list(&mut self, ui: &mut egui::Ui) {
        self.show_card_list(ui, CardList::Stopped);
    }

    /// Orientation dispatch (R4): same cards, same order, different container.
    fn show_card_list(&mut self, ui: &mut egui::Ui, list: CardList) {
        match self.orientation {
            WindowOrientation::Vertical => self.show_stacked_cards(ui, list),
            WindowOrientation::Horizontal => self.show_card_row(ui, list),
        }
    }

    /// Vertical arrangement, unchanged from the pre-Task 2 rendering.
    fn show_stacked_cards(&mut self, ui: &mut egui::Ui, list: CardList) {
        egui::ScrollArea::vertical().show(ui, |scroll_ui| {
            self.render_cards(scroll_ui, list);
        });
    }

    /// DT2-3: ONE non-wrapped card row inside a both-axes scroll area; when
    /// the row width exceeds the capped window it scrolls horizontally
    /// without height growth (R8, OP-T2-5).
    fn show_card_row(&mut self, ui: &mut egui::Ui, list: CardList) {
        egui::ScrollArea::both().show(ui, |scroll_ui| {
            scroll_ui.horizontal(|row_ui| {
                self.render_cards(row_ui, list);
            });
        });
    }

    fn render_cards(&mut self, ui: &mut egui::Ui, list: CardList) {
        let stored_timers = self.timers_of(list);
        if stored_timers.is_empty() {
            ui.label(list.empty_label());
            return;
        }
        let app_state: &'a AppState = self.app_state;
        let money_symbol = app_state.settings().hourly_rate_defaults().symbol();
        for stored_timer in stored_timers {
            let mut card = TimerCard {
                stored_timer,
                now: self.now,
                segment_visibility: self.app_state.settings().segment_visibility(),
                money_symbol,
                debounce: &mut *self.debounce,
                actions: &mut *self.actions,
            };
            card.show(ui);
        }
    }

    /// Reads through the `&'a AppState` field so the returned slice's
    /// lifetime is independent of the `&mut self` borrow (same borrow
    /// structure as the pre-Task 2 `render_cards` call sites).
    fn timers_of(&self, list: CardList) -> &'a [StoredTimer] {
        match list {
            CardList::Active => self.app_state.active_timers_newest_first(),
            CardList::Stopped => self.app_state.stopped_timers(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CardList;

    #[test]
    fn empty_labels_match_the_pinned_texts() {
        assert_eq!(CardList::Active.empty_label(), "No active timers.");
        assert_eq!(CardList::Stopped.empty_label(), "No stopped timers.");
    }
}
