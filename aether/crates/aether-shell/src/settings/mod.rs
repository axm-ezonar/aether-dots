mod pages_shell;
mod pages_system;
mod pages_visual;

use gtk4::prelude::*;
use gtk4::{
    Align, Application, Box as GtkBox, Button, Entry, Label, Orientation, ScrolledWindow, Window,
};
use std::cell::RefCell;
use std::rc::Rc;

use crate::state::SharedState;

pub struct SettingsHandle {
    pub open_page: Rc<dyn Fn(Option<String>)>,
    pub toggle: Rc<dyn Fn()>,
}

pub struct SettingsPageMeta {
    pub id: &'static str,
    pub number: u8,
    pub title: &'static str,
    pub group: &'static str,
}

pub const SETTINGS_PAGES: &[SettingsPageMeta] = &[
    SettingsPageMeta { id: "overview", number: 1, title: "Overview & Quick Studio", group: "Visual" },
    SettingsPageMeta { id: "theme-styles", number: 2, title: "Theme Styles & Presets", group: "Visual" },
    SettingsPageMeta { id: "liquid-glass", number: 3, title: "Liquid Glass & Optics", group: "Visual" },
    SettingsPageMeta { id: "palettes", number: 4, title: "Color Palette Studio", group: "Visual" },
    SettingsPageMeta { id: "wallpapers", number: 5, title: "Adaptive Wallpaper Studio", group: "Visual" },
    SettingsPageMeta { id: "cursor", number: 6, title: "Cursor Studio", group: "Visual" },
    SettingsPageMeta { id: "icons", number: 7, title: "Modern Icon Studio", group: "Visual" },
    SettingsPageMeta { id: "typography", number: 8, title: "Typography & Scale", group: "Visual" },
    SettingsPageMeta { id: "topbar", number: 9, title: "Top Bar Builder", group: "Shell" },
    SettingsPageMeta { id: "island", number: 10, title: "Dynamic Island Studio", group: "Shell" },
    SettingsPageMeta { id: "workspaces", number: 11, title: "Workspace Switcher Studio", group: "Shell" },
    SettingsPageMeta { id: "dock", number: 12, title: "Dock Studio", group: "Shell" },
    SettingsPageMeta { id: "dashboard", number: 13, title: "Unified Dashboard Studio", group: "Shell" },
    SettingsPageMeta { id: "control-center", number: 14, title: "Control Center Studio", group: "Shell" },
    SettingsPageMeta { id: "spotlight", number: 15, title: "Spotlight Command Palette", group: "Shell" },
    SettingsPageMeta { id: "notifications", number: 16, title: "Notifications & OSD Studio", group: "Shell" },
    SettingsPageMeta { id: "lockscreen", number: 17, title: "Lockscreen & Idle Studio", group: "Shell" },
    SettingsPageMeta { id: "widgets", number: 18, title: "Desktop Widgets Studio", group: "System" },
    SettingsPageMeta { id: "animations", number: 19, title: "Animations & Motion Studio", group: "System" },
    SettingsPageMeta { id: "hyprland", number: 20, title: "Hyprland Window & Layout", group: "System" },
    SettingsPageMeta { id: "shaders", number: 21, title: "Screen Shaders & Grading", group: "System" },
    SettingsPageMeta { id: "zoom-display", number: 22, title: "Adaptive Zoom & Display", group: "System" },
    SettingsPageMeta { id: "input", number: 23, title: "Input, Touchpad & Touch", group: "System" },
    SettingsPageMeta { id: "audio", number: 24, title: "Audio & PipeWire Engine", group: "System" },
    SettingsPageMeta { id: "terminal", number: 25, title: "Terminal & CLI Studio", group: "System" },
    SettingsPageMeta { id: "power-dotfiles", number: 26, title: "Power, Battery & Dotfiles", group: "System" },
];

pub fn build_settings_studio(app: &Application, state: SharedState) -> SettingsHandle {
    let window = Window::builder()
        .application(app)
        .title("Aether Settings Studio")
        .default_width(1140)
        .default_height(740)
        .build();
    window.add_css_class("aether-settings-window");
    window.connect_close_request(|w| {
        w.set_visible(false);
        glib::Propagation::Stop
    });

    let outer = GtkBox::new(Orientation::Horizontal, 0);
    outer.set_hexpand(true);
    outer.set_vexpand(true);

    // Searchable left sidebar
    let sidebar = GtkBox::new(Orientation::Vertical, 10);
    sidebar.add_css_class("aether-sidebar");
    sidebar.set_size_request(280, -1);

    let brand_row = GtkBox::new(Orientation::Horizontal, 8);
    let brand_lbl = Label::new(Some("Aether Studio"));
    brand_lbl.add_css_class("aether-title");
    brand_lbl.set_hexpand(true);
    brand_lbl.set_halign(Align::Start);
    let count_badge = Label::new(Some("26"));
    count_badge.add_css_class("aether-badge");
    brand_row.append(&brand_lbl);
    brand_row.append(&count_badge);
    sidebar.append(&brand_row);

    let search = Entry::new();
    search.set_placeholder_text(Some("Search 26 settings pages..."));
    sidebar.append(&search);

    let nav_scroll = ScrolledWindow::new();
    nav_scroll.set_vexpand(true);
    let nav_list = GtkBox::new(Orientation::Vertical, 3);
    nav_scroll.set_child(Some(&nav_list));
    sidebar.append(&nav_scroll);

    // Right content viewport
    let content_col = GtkBox::new(Orientation::Vertical, 0);
    content_col.set_hexpand(true);
    content_col.set_vexpand(true);

    let top_bar = GtkBox::new(Orientation::Horizontal, 10);
    top_bar.set_margin_top(14);
    top_bar.set_margin_bottom(10);
    top_bar.set_margin_start(20);
    top_bar.set_margin_end(20);
    let page_heading = Label::new(Some("Overview & Quick Studio"));
    page_heading.add_css_class("aether-hero");
    page_heading.set_hexpand(true);
    page_heading.set_halign(Align::Start);

    let snap_btn = Button::with_label("Save Snapshot");
    snap_btn.add_css_class("aether-btn");
    {
        let st_s = Rc::clone(&state);
        snap_btn.connect_clicked(move |b| {
            if st_s.borrow().config.export_snapshot(Some("studio")).is_ok() {
                b.set_label("Snapshot Saved");
            }
        });
    }
    top_bar.append(&page_heading);
    top_bar.append(&snap_btn);
    content_col.append(&top_bar);

    let page_scroll = ScrolledWindow::new();
    page_scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    page_scroll.set_vexpand(true);
    page_scroll.set_hexpand(true);
    let page_host = GtkBox::new(Orientation::Vertical, 14);
    page_host.set_margin_top(6);
    page_host.set_margin_bottom(24);
    page_host.set_margin_start(20);
    page_host.set_margin_end(20);
    page_scroll.set_child(Some(&page_host));
    content_col.append(&page_scroll);

    outer.append(&sidebar);
    outer.append(&content_col);
    window.set_child(Some(&outer));

    let active_page_id = Rc::new(RefCell::new("overview".to_string()));
    let nav_buttons: Rc<RefCell<Vec<(String, Button)>>> = Rc::new(RefCell::new(Vec::new()));

    let render_page: Rc<dyn Fn(String)> = {
        let host = page_host.clone();
        let heading = page_heading.clone();
        let st_ref = Rc::clone(&state);
        let active_id = Rc::clone(&active_page_id);
        let nav_btns = Rc::clone(&nav_buttons);
        Rc::new(move |page_id: String| {
            *active_id.borrow_mut() = page_id.clone();
            for (id, btn) in nav_btns.borrow().iter() {
                if id == &page_id {
                    btn.remove_css_class("aether-nav-btn");
                    btn.add_css_class("aether-nav-btn-active");
                } else {
                    btn.remove_css_class("aether-nav-btn-active");
                    btn.add_css_class("aether-nav-btn");
                }
            }

            let meta = SETTINGS_PAGES
                .iter()
                .find(|p| p.id == page_id)
                .unwrap_or(&SETTINGS_PAGES[0]);
            heading.set_text(&format!("{:02}  {}", meta.number, meta.title));

            while let Some(ch) = host.first_child() {
                host.remove(&ch);
            }

            let built = match meta.id {
                "overview" => pages_visual::page_overview(Rc::clone(&st_ref)),
                "theme-styles" => pages_visual::page_theme_styles(Rc::clone(&st_ref)),
                "liquid-glass" => pages_visual::page_liquid_glass(Rc::clone(&st_ref)),
                "palettes" => pages_visual::page_color_palettes(Rc::clone(&st_ref)),
                "wallpapers" => pages_visual::page_wallpapers(Rc::clone(&st_ref)),
                "cursor" => pages_visual::page_cursor(Rc::clone(&st_ref)),
                "icons" => pages_visual::page_icons(Rc::clone(&st_ref)),
                "typography" => pages_visual::page_typography(Rc::clone(&st_ref)),
                "topbar" => pages_shell::page_topbar(Rc::clone(&st_ref)),
                "island" => pages_shell::page_island(Rc::clone(&st_ref)),
                "workspaces" => pages_shell::page_workspaces(Rc::clone(&st_ref)),
                "dock" => pages_shell::page_dock(Rc::clone(&st_ref)),
                "dashboard" => pages_shell::page_dashboard(Rc::clone(&st_ref)),
                "control-center" => pages_shell::page_control_center(Rc::clone(&st_ref)),
                "spotlight" => pages_shell::page_spotlight(Rc::clone(&st_ref)),
                "notifications" => pages_shell::page_notifications(Rc::clone(&st_ref)),
                "lockscreen" => pages_shell::page_lockscreen(Rc::clone(&st_ref)),
                "widgets" => pages_system::page_widgets(Rc::clone(&st_ref)),
                "animations" => pages_system::page_animations(Rc::clone(&st_ref)),
                "hyprland" => pages_system::page_hyprland(Rc::clone(&st_ref)),
                "shaders" => pages_system::page_shaders(Rc::clone(&st_ref)),
                "zoom-display" => pages_system::page_zoom_display(Rc::clone(&st_ref)),
                "input" => pages_system::page_input(Rc::clone(&st_ref)),
                "audio" => pages_system::page_audio(Rc::clone(&st_ref)),
                "terminal" => pages_system::page_terminal(Rc::clone(&st_ref)),
                _ => pages_system::page_power_dotfiles(Rc::clone(&st_ref)),
            };
            host.append(&built);
        })
    };

    let populate_nav: Rc<dyn Fn(String)> = {
        let nl = nav_list.clone();
        let btns = Rc::clone(&nav_buttons);
        let active_id = Rc::clone(&active_page_id);
        let render = Rc::clone(&render_page);
        Rc::new(move |query: String| {
            while let Some(ch) = nl.first_child() {
                nl.remove(&ch);
            }
            btns.borrow_mut().clear();
            let q = query.to_ascii_lowercase();
            let cur = active_id.borrow().clone();

            for meta in SETTINGS_PAGES {
                if !q.is_empty()
                    && !meta.title.to_ascii_lowercase().contains(&q)
                    && !meta.group.to_ascii_lowercase().contains(&q)
                    && !meta.id.contains(&q)
                {
                    continue;
                }
                let btn = Button::new();
                btn.add_css_class(if cur == meta.id {
                    "aether-nav-btn-active"
                } else {
                    "aether-nav-btn"
                });
                let row = GtkBox::new(Orientation::Horizontal, 8);
                let num = Label::new(Some(&format!("{:02}", meta.number)));
                num.add_css_class("aether-mono");
                num.add_css_class("aether-muted");
                let lbl = Label::new(Some(meta.title));
                lbl.set_halign(Align::Start);
                lbl.set_hexpand(true);
                lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                row.append(&num);
                row.append(&lbl);
                btn.set_child(Some(&row));

                let id_s = meta.id.to_string();
                let ren = Rc::clone(&render);
                btn.connect_clicked(move |_| ren(id_s.clone()));
                nl.append(&btn);
                btns.borrow_mut().push((meta.id.to_string(), btn));
            }
        })
    };

    populate_nav(String::new());
    {
        let pop = Rc::clone(&populate_nav);
        search.connect_changed(move |e| pop(e.text().to_string()));
    }

    let open_page: Rc<dyn Fn(Option<String>)> = {
        let w = window.clone();
        let ren = Rc::clone(&render_page);
        let act = Rc::clone(&active_page_id);
        Rc::new(move |page: Option<String>| {
            let target = page.unwrap_or_else(|| act.borrow().clone());
            ren(target);
            w.present();
        })
    };

    let toggle: Rc<dyn Fn()> = {
        let w = window.clone();
        let open_p = Rc::clone(&open_page);
        Rc::new(move || {
            if w.is_visible() {
                w.set_visible(false);
            } else {
                open_p(None);
            }
        })
    };

    SettingsHandle { open_page, toggle }
}
