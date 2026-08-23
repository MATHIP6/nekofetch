pub mod utils;

use core::iter::Iterator;

use sysinfo::System;

use crate::utils::{LOGO, format_time, print_colors};

struct FetchElement {
    element: String,
    value: String,
}

impl FetchElement {
    pub fn new(element: String, value: String) -> Self {
        FetchElement { element, value }
    }
}

fn main() {
    let mut logo_size = 0;
    for line in LOGO.lines() {
        if line.len() > logo_size {
            logo_size = line.len();
        }
    }

    let elements = vec![
        FetchElement::new(String::from("Distro"), System::name().unwrap()),
        // FetchElement::new(String::from("Memory"), String::from("4G")),
        FetchElement::new(String::from("Kernel"), System::kernel_long_version()),
        // FetchElement::new(
        //     String::from("WM"),
        //     std::env::var("DESKTOP_SESSION").unwrap(),
        // ),
        FetchElement::new(String::from("WM"), std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "Unknown".to_string())),
        FetchElement::new(
            String::from("Shell"),
            std::env::var("SHELL")
                .unwrap()
                .split("/")
                .last()
                .unwrap()
                .to_string(),
        ),
        FetchElement::new(
            String::from("Terminal"),
            std::env::var("TERM")
                .unwrap_or_else(|_| "Unknown".to_string())
                .replace("xterm-", ""),
        ),
        FetchElement::new(String::from("Uptime"), format_time(System::uptime())),
    ];

    let mut key_size = 0;
    for element in &elements {
        if element.element.len() > key_size {
            key_size = element.element.len();
        }
    }
    key_size += 1;
    let mut fetch_elements = vec![];
    fetch_elements.push(String::new());
    fetch_elements.push(format!("┌{}┐", String::from("─").repeat(key_size + 1)));

    for (i, element) in elements.iter().enumerate() {
        let size = key_size - element.element.len();
        let color = format!("\x1b[{}m", 31 + i);
        fetch_elements.push(format!(
            "│ {}{}{}\x1b[0m│ {}",
            color,
            element.element,
            String::from(" ").repeat(size),
            element.value
        ));
    }

    fetch_elements.push(format!("└{}┘", String::from("─").repeat(key_size + 1)));
    fetch_elements.push(format!("{}", print_colors()));

    for (i, line) in LOGO.lines().enumerate() {
        let logo_space = logo_size - line.len();
        let logo_line = format!("{}{}  ", line, String::from(" ").repeat(logo_space));
        if i < fetch_elements.len() {
            fetch_elements[i] = format!(" \x1b[34m{}\x1b[0m  {}", logo_line, fetch_elements[i]);
            continue;
        }
        fetch_elements.push(String::from(line));
    }
    for element in fetch_elements {
        println!("\x1b[34m{}\x1b[0m", element);
    }

    format_time(System::uptime());
    // println!("Name: {:?}", System::name());
    // println!("┌─────────┐");
    // println!("│ OS      │ Arch btw");
    // println!("│ Memory  │ 3G/8G");
    // println!("│ Neko    │ SAMA !!!");
    // println!("└─────────┘")
}
