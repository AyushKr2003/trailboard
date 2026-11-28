//! Cookies.

use scene::Node;

use crate::app::{App, Confirm, local_ms, now_ms, visits_for};
use crate::ui::omnibox::{Omnibox, Target};
use crate::ui::palette;

impl App {
    /// *Clear cookies*: asks first, as it signs you out everywhere.
    pub(crate) fn ask_clear_cookies(&mut self) {
        self.omnibox = None;
        self.confirm = Some(Confirm::ClearCookies);
        self.toast("Delete all cookies? Sites will sign you out · Enter deletes · Esc keeps them");
    }

    pub(crate) fn clear_cookies(&mut self) {
        self.confirm = None;
        if web::prefs::clear_cookies() {
            log::info!("cookies cleared");
            self.toast("Cookies deleted");
        } else {
            self.toast("Couldn't delete cookies");
        }
    }

    /// The rows under a list field: the palette's, the history view's, an
    /// address bar's….
    pub(crate) fn list_rows(&self, ob: &Omnibox) -> Vec<palette::Row> {
        if ob.target == Target::Photo {
            let current = self.spaces.active_entry().photo.as_deref();
            return palette::photo_rows(&ob.text, &self.photo_files, current, self.wallpaper.is_some());
        }
        if ob.target == Target::AllowedSites {
            return palette::allowed_rows(&ob.text, &self.blocking.allowed_sites(), &self.scene);
        }
        if ob.target == Target::Messages {
            return self.message_rows(&ob.text);
        }
        if ob.target == Target::Downloads {
            let missing = |p: &str| std::fs::symlink_metadata(p).is_err();
            return palette::download_rows(&ob.text, &self.downloads, missing, local_ms(now_ms()), local_ms);
        }
        if ob.target == Target::History {
            let visits = visits_for(&self.page_index, &self.visits_cache, &ob.text, true);
            return palette::history_rows(&ob.text, &self.scene, &visits, local_ms(now_ms()), local_ms);
        }
        if ob.target.is_address() {
            // Nothing typed (or the address Ctrl+L put there, all
            // selected): the pages seen last; else history matching it.
            let fresh = ob.text.trim().is_empty() || ob.select_all;
            // A private space doesn't show the pages seen last (as its start page).
            let visits = match fresh {
                true if self.is_private() => Vec::new(),
                true => visits_for(&self.page_index, &self.visits_cache, "", true),
                false => visits_for(&self.page_index, &self.visits_cache, &ob.text, false),
            };
            let detail = match ob.target {
                Target::Focused if self.focused_page().is_some() => "This card",
                Target::Beside | Target::Behind => "Beside",
                _ => "New card",
            };
            return palette::address_rows(&ob.text, fresh, &visits, &self.settings, detail);
        }
        if palette::is_command(ob.query()) {
            return palette::command_rows(ob.query(), &self.recent_commands, &self.keys.aliases, &|k, x| self.command_values(k, x));
        }
        let visits = visits_for(&self.page_index, &self.visits_cache, &ob.text, false);
        let closed: Vec<&Node> = self.closed.iter().map(|(n, _)| n).collect();
        palette::rows(&ob.text, &self.scene, &self.used, &closed, &self.spaces, &visits, &self.settings)
    }

    /// The panel the list under field `ob` is laid out in, for its `rows`:
    /// the palette's rows sit in labelled sections.
    pub(crate) fn list_panel(&self, ob: &Omnibox, rows: &[palette::Row]) -> palette::Panel {
        match ob.target {
            Target::Palette => palette::Panel::new(self.viewport(), self.ui(), palette::sections(rows, ob.query())),
            _ => palette::Panel::plain(self.viewport(), self.ui(), rows.len()),
        }
    }

    /// Ctrl+H: the history view, every page kept, newest first.
    pub(crate) fn open_history(&mut self) {
        self.menu = None;
        self.link_hints = None;
        self.finish_arrange(true);
        self.omnibox = Some(Omnibox::new("", Target::History));
        log::info!("history open");
    }
}
