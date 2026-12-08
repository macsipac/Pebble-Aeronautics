//! Plugin configuration: a plain `key = value` file (`config.properties`) in the plugin's data folder.
//! It is created with all defaults and comments on first start; edit it and restart the server (or reload the plugin).
//! Unknown keys and unparsable values are ignored (the default is used), so a typo never breaks the plugin.
//!
//! To add a setting, add one line to the `config!` list below: field, type, default and description.

use std::cell::Cell;
use std::path::Path;

const HEADER: &str = "# Physics plugin configuration. Lines are `key = value`; `#` starts a comment.\n# Restart the server (or reload the plugin) after editing.\n";

macro_rules! config {
    ($($name:ident: $ty:ty = $def:expr, $doc:literal;)*) => {
        #[derive(Clone, Copy, Debug)]
        pub struct PluginConfig { $(pub $name: $ty,)* }

        impl Default for PluginConfig {
            fn default() -> Self { Self { $($name: $def,)* } }
        }

        impl PluginConfig {
            fn describe(&self) -> String {
                let mut s = String::from(HEADER);
                $( s += &format!("\n# {}\n{} = {}\n", $doc, stringify!($name), self.$name); )*
                s
            }

            fn parse(text: &str) -> Self {
                let mut c = Self::default();
                for line in text.lines() {
                    let line = line.split('#').next().unwrap_or("").trim();
                    let Some((k, v)) = line.split_once('=') else { continue };
                    let (k, v) = (k.trim(), v.trim());
                    $( if k == stringify!($name) { if let Ok(x) = v.parse() { c.$name = x; } } )*
                }
                c.leaf_decay_chance_per_second = c.leaf_decay_chance_per_second.clamp(0.0, 1.0);
                c.leaf_check_interval_ticks = c.leaf_check_interval_ticks.max(1);
                c.tree_max_blocks = c.tree_max_blocks.max(4);
                c
            }
        }
    };
}

config! {
    trees_enabled: bool = false, "Breaking a log of a natural tree turns the tree into falling physics blocks. Off by default.";
    tree_min_logs: usize = 3, "Connected logs needed for a log structure to count as a tree.";
    tree_min_leaves: usize = 4, "Leaves of the same species touching the logs needed to count as a tree (keeps log cabins safe).";
    tree_max_logs: usize = 250, "Log blobs bigger than this are not trees (forests, big builds).";
    tree_require_ground: bool = true, "The trunk must stand on dirt / grass / podzol / sand ... and not on a built floor.";
    tree_max_blocks: usize = 100, "Max blocks (logs first, then leaves) in one felled tree.";
    tree_leaf_reach: u32 = 4, "How many blocks away from the trunk leaves still come along.";
    tree_push_base: f32 = 0.8, "Sideways push of the tree top in blocks/s: base + per_tonne * (tree mass in tonnes), capped at max. Raise these if big trees don't fall over.";
    tree_push_per_tonne: f32 = 0.4, "See tree_push_base.";
    tree_push_max: f32 = 3.0, "See tree_push_base.";
    leaves_ghost: bool = true, "Leaf blocks in physics bodies have no collision at all.";
    leaf_decay_chance_per_second: f32 = 0.1, "Chance per second that a leaf block disappears (0.1 = 1 in 10).";
    leaf_vanish_inside_blocks: bool = true, "Leaves that are inside a block disappear.";
    leaf_check_interval_ticks: u64 = 5, "How often leaves are checked, in ticks (20 ticks = 1 second).";
}

thread_local! { static CONFIG: Cell<PluginConfig> = Cell::new(PluginConfig::default()); }

/// The current configuration (a cheap copy).
pub fn cfg() -> PluginConfig { CONFIG.with(Cell::get) }

/// Loads (or creates) `config.properties`. The plugin needs the `fs.read.data` / `fs.write.data` permissions.
/// The data folder is tried as the server reports it, then as the WASI root, since the guest's view of the
/// preopened folder can differ.
pub fn load(data_folder: &str) {
    let dirs = [data_folder, ".", "/", "/data"];
    let found = dirs.iter().find_map(|d| std::fs::read_to_string(Path::new(d).join("config.properties")).ok());
    if let Some(text) = found {
        CONFIG.with(|x| x.set(PluginConfig::parse(&text)));
        return;
    }
    let defaults = PluginConfig::default();
    for d in dirs {
        let _ = std::fs::create_dir_all(d);
        if std::fs::write(Path::new(d).join("config.properties"), defaults.describe()).is_ok() {
            eprintln!("[physics] created config.properties in '{d}'");
            break;
        }
    }
    CONFIG.with(|x| x.set(defaults));
}
