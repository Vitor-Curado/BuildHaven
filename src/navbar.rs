use serde::Serialize;

#[derive(Clone, Copy)]
pub struct NavItem {
    pub title: &'static str,
    pub href: &'static str,
    pub icon: &'static str,
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
}

#[derive(Clone, Copy)]
pub struct Language {
    pub code: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
}

#[derive(Clone, Copy, Serialize)]
pub struct DocItem {
    pub title: &'static str,
    pub slug: &'static str,
    pub markdown: &'static str,
}

pub const THEMES: &[Theme] = &[
    Theme {
        id: "sunset",
        name: "Sunset",
        icon: "sunset.png",
    },
    Theme {
        id: "night",
        name: "Night",
        icon: "night.png",
    },
    Theme {
        id: "forest",
        name: "Forest",
        icon: "forest.png",
    },
    Theme {
        id: "ocean",
        name: "Ocean",
        icon: "ocean.png",
    },
    Theme {
        id: "amethyst",
        name: "Amethyst",
        icon: "amethyst.png",
    },
    Theme {
        id: "burgundy",
        name: "Burgundy",
        icon: "burgundy.png",
    },
];

pub const DOCS: &[DocItem] = &[
    DocItem {
        title: "BuildHaven",
        slug: "buildhaven",
        markdown: include_str!("../docs/buildhaven.md"),
    },
    DocItem {
        title: "Tech stack",
        slug: "tech-stack",
        markdown: include_str!("../docs/tech-stack.md"),
    },
    DocItem {
        title: "Setup",
        slug: "setup",
        markdown: include_str!("../docs/setup.md"),
    },
];
