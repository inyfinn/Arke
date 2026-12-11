//! Settings › Context menu: which entries the folder's menu shows and in what order, and the
//! extra "Open with" programs (`menuprefs.rs` draws them). The page's own state is the box a
//! program's path is typed into.

use gpui::{AnyElement, Context, Entity, Window, div, prelude::*};

use rust_i18n::t;

use super::rows::{card, switch};
use super::{Page, SettingsPanel};
use crate::assets::Icon;
use crate::settings::SettingsStore;
use crate::text_input::{InputEvent, TextInput};
use crate::theme;

/// "Show More options in the menu itself": the switch that puts the Windows and other programs'
/// items in the main menu.
pub(super) fn expand_more(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Menu,
        t!("settings.expand_more_options"),
        Some(t!("settings.expand_more_options_desc")),
        switch("expand-more-options", p.s.expand_more_options, |st| {
            st.expand_more_options = !st.expand_more_options;
        }),
    )
}

/// "Only the Windows menu": the context menu without Arke's own rows.
pub(super) fn native_only(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Menu,
        t!("settings.menu_native_only"),
        Some(t!("settings.menu_native_only_desc")),
        switch("menu-native-only", p.s.menu_native_only, |st| {
            st.menu_native_only = !st.menu_native_only;
        }),
    )
}

/// Every entry of Arke's own that can be turned off: all on, or all off.
pub(super) fn all_entries(_: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let set_all = |hide: bool| {
        move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
            SettingsStore::global(cx).update(cx, |store, cx| {
                store.update(
                    |st| {
                        st.menu_hidden = if hide {
                            super::super::menuprefs::switchable_keys()
                                .filter(|k| *k != "more_options")
                                .map(str::to_owned)
                                .collect()
                        } else {
                            Vec::new()
                        };
                    },
                    cx,
                );
            });
        }
    };
    card(
        Icon::Menu,
        t!("settings.menu_all_entries"),
        None,
        div()
            .flex()
            .gap(theme::s_8())
            .child(super::rows::text_button(
                "menu-show-all",
                t!("settings.menu_show_all"),
                set_all(false),
            ))
            .child(super::rows::text_button(
                "menu-hide-all",
                t!("settings.menu_hide_all"),
                set_all(true),
            ))
            .into_any_element(),
    )
}

/// The whole page: its groups, one under the other as a page's are.
pub(super) fn draw(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let sections = super::super::menuprefs::menu_section(
        p.s,
        &p.panel.app_input,
        (&p.panel.menu_rows, &p.panel.focus),
        p.window,
        cx,
    );
    div()
        .flex()
        .flex_col()
        .gap(theme::s_8())
        .children(sections)
        .into_any_element()
}

impl SettingsPanel {
    /// New app path field. Enter adds it (quotes from Explorer's "Copy as path" are stripped), Esc cancels.
    pub(super) fn on_app_input(
        &mut self,
        input: &Entity<TextInput>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if *event == InputEvent::Changed {
            return;
        }
        if *event == InputEvent::Confirm {
            let text = input.read(cx).committed_text();
            let text = text.trim().trim_matches('"').trim().to_string();
            if !text.is_empty() {
                let exe = std::path::PathBuf::from(text);
                input.update(cx, |input, cx| input.set_text("", cx));
                SettingsStore::global(cx).update(cx, |store, cx| {
                    store.update(
                        |st| {
                            if !st.open_with_extra.contains(&exe) {
                                st.open_with_extra.push(exe);
                            }
                        },
                        cx,
                    );
                });
            }
        }
        window.focus(&self.focus, cx);
    }
}
