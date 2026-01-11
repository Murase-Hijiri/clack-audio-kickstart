mod audio_processor;
mod boilerplate;
mod params;

use clack_plugin::prelude::*;

pub use crate::boilerplate::{{ struct_prefix }}Plugin;

clack_export_entry!(SinglePluginEntry<{{ struct_prefix }}Plugin>);
