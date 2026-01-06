use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yewdux::prelude::*;

use crate::components::animation::Animation;
use crate::store::{State, Theme};

#[derive(PartialEq, Properties, Clone)]
pub struct ThemeButtonProps {
    onclick: Callback<MouseEvent>,
}

#[function_component(ThemeButton)]
pub fn theme_button(props: &ThemeButtonProps) -> Html {
    let ThemeButtonProps { onclick } = props;
    let (state, _) = use_store::<State>();

    let icon_data = match state.theme {
        Theme::Dark => IconData::OCTICONS_MOON_16,
        _ => IconData::OCTICONS_SUN_16,
    };

    let classes = vec![
        "inline-flex",
        "items-center",
        "justify-center",
        "rounded-md",
        "text-sm",
        "font-medium",
        "ring-offset-background",
        "transition-colors",
        "focus-visible:outline-none",
        "focus-visible:ring-2",
        "focus-visible:ring-ring",
        "focus-visible:ring-offset-2",
        "disabled:pointer-events-none",
        "disabled:opacity-50",
        "h-10",
        "px-2",
        "py-2",
        "bg-emerald-600",
        "text-slate-100",
        "hover:bg-emerald-600/90",
    ];

    html! {
        <button class={classes!(classes)} {onclick}>
            <Icon data={icon_data} />
        </button>
    }
}

#[derive(PartialEq, Properties, Clone)]
pub struct ThemeMenuButtonProps {
    theme: Theme,
    onclick: Callback<Theme>,
}

#[function_component(ThemeMenuButton)]
pub fn theme_menu_button(props: &ThemeMenuButtonProps) -> Html {
    let ThemeMenuButtonProps { theme, onclick } = props;
    let icon_data = match theme.clone() {
        Theme::Dark => IconData::OCTICONS_MOON_16,
        _ => IconData::OCTICONS_SUN_16,
    };

    let handle_click = {
        let onclick = onclick.clone();
        let theme = theme.clone();

        Callback::from(move |_| {
            onclick.emit(theme.clone());
        })
    };

    let classes = vec![
        "inline-flex",
        "items-center",
        "justify-center",
        "rounded-md",
        "text-sm",
        "font-medium",
        "ring-offset-background",
        "transition-colors",
        "focus-visible:outline-none",
        "focus-visible:ring-2",
        "focus-visible:ring-ring",
        "focus-visible:ring-offset-2",
        "disabled:pointer-events-none",
        "disabled:opacity-50",
        "h-10",
        "px-2",
        "py-2",
        "bg-emerald-600",
        "text-slate-100",
        "hover:bg-emerald-600/90",
    ];

    html! {
        <li>
            <button class={classes!(classes)} onclick={handle_click}>
                <Icon data={icon_data} />
            </button>
        </li>
    }
}

#[function_component(ThemeMenu)]
pub fn theme_menu() -> Html {
    let is_open = use_state(|| false);
    let (_, dispatch) = use_store::<State>();

    let handle_click = {
        let is_open = is_open.clone();
        Callback::from(move |_| is_open.set(!*is_open))
    };

    let close_cb = {
        let is_open = is_open.clone();
        Callback::from(move |_| is_open.set(false))
    };

    let handle_theme = dispatch.reduce_mut_callback_with(move |state, theme: Theme| {
        state.set_theme(theme);
        close_cb.emit(());
    });

    // FIXME: need to fix how the menu is revealed for fade out to work
    let xyz = if *is_open { "fade in" } else { "fade out" };

    html! {
        <div class="fixed top-4 right-4 z-50 flex flex-row gap-2">
            if *is_open {
                <Animation xyz={xyz}>
                    <ul class="flex flex-row">
                        <ThemeMenuButton
                            theme={Theme::Light}
                            onclick={handle_theme.clone()}
                        />
                        <ThemeMenuButton
                            theme={Theme::Dark}
                            onclick={handle_theme.clone()}
                        />
                    </ul>
                </Animation>
            } else {
                <ThemeButton onclick={handle_click} />
            }
        </div>
    }
}
