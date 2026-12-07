#![allow(unused)]
pub mod fomod;
pub mod nexus;
pub mod steam;

pub mod helpers {
    /// simply takes a file path beginning with a tilde (~) and qualifies it to one that can be read by std::fs
    pub fn absolve_home_paths(v: &str) -> String {
        if v.chars().collect::<Vec<char>>()[0] == '~' {
            if let Some(home) = std::env::home_dir() {
                (String::from(home.to_str().unwrap()) + v.split_at(1).1).to_owned()
            } else {
                v.to_string()
            }
        } else {
            v.to_string()
        }
    }
}