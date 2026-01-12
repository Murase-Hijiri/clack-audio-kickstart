use std::sync::atomic::{AtomicU32, Ordering};

use clack_extensions::audio_ports::{
    AudioPortFlags, AudioPortInfo, AudioPortInfoWriter, AudioPortType, PluginAudioPorts,
    PluginAudioPortsImpl,
};
use clack_extensions::params::PluginParams;
use clack_extensions::state::PluginState;
use clack_plugin::prelude::*;

use crate::audio_processor::{{ struct_prefix }}PluginAudioProcessor;
use crate::params::{{ struct_prefix }}Params;

// --------------------------------------------------------------------------------
// --- SECTION 1: AtomicF32 ---
// --------------------------------------------------------------------------------
// This section depends on AtomicF32.
/// Packs a `f32` into the bytes of an `u32`.
///
/// The resulting value is meaningless and should not be used directly, except for unpacking with [`f32_from_u32_bytes`].
///
/// This is an internal helper used by [`AtomicF32`].
fn f32_to_u32_bytes(value: f32) -> u32 {
    u32::from_ne_bytes(value.to_ne_bytes())
}

/// The counterpart to [`f32_to_u32_bytes`].
fn f32_from_u32_bytes(bytes: u32) -> f32 {
    f32::from_ne_bytes(bytes.to_ne_bytes())
}

/// A small helper to atomically load and store an `f32` value.
pub(crate) struct AtomicF32(AtomicU32);

impl AtomicF32 {
    /// Creates a new atomic `f32`.
    pub(crate) fn new(value: f32) -> Self {
        Self(AtomicU32::new(f32_to_u32_bytes(value)))
    }

    /// Stores the given `value` using the given `order`ing.
    pub(crate) fn store(&self, value: f32, order: Ordering) {
        self.0.store(f32_to_u32_bytes(value), order)
    }

    /// Loads the contained `value` using the given `order`ing.
    pub(crate) fn load(&self, order: Ordering) -> f32 {
        f32_from_u32_bytes(self.0.load(order))
    }
}

// --------------------------------------------------------------------------------
// --- SECTION 2: Shared Object  ---
// --------------------------------------------------------------------------------
// This section depends on Params (in `params.rs`).
/// The plugin data that gets shared between the Main Thread and the Audio Thread.
pub struct {{ struct_prefix }}PluginShared {
    /// The plugin's parameter values.
    pub(crate) params: {{ struct_prefix }}Params,
}

impl PluginShared<'_> for {{ struct_prefix }}PluginShared {}

// --------------------------------------------------------------------------------
// --- SECTION 3: Main Thread Implementation  ---
// --------------------------------------------------------------------------------
// This section depends on clack_extension::audio_ports and PluginShared.
/// The data that belongs to the main thread of our plugin.
pub struct {{ struct_prefix }}PluginMainThread<'a> {
    /// A reference to the plugin's shared data.
    pub(crate) shared: &'a {{ struct_prefix }}PluginShared,
}

impl<'a> PluginMainThread<'a, {{ struct_prefix }}PluginShared> for {{ struct_prefix }}PluginMainThread<'a> {}

impl PluginAudioPortsImpl for {{ struct_prefix }}PluginMainThread<'_> {
    fn count(&mut self, _is_input: bool) -> u32 {
        1
    }

    fn get(&mut self, index: u32, _is_input: bool, writer: &mut AudioPortInfoWriter) {
        if index == 0 {
            writer.set(&AudioPortInfo {
                id: ClapId::new(0),
                name: b"main",
                channel_count: 2,
                flags: AudioPortFlags::IS_MAIN,
                port_type: Some(AudioPortType::STEREO),
                in_place_pair: None,
            });
        }
    }
}
// --------------------------------------------------------------------------------
// --- SECTION 4: Construct the Plugin  ---
// --------------------------------------------------------------------------------
// This section depends on many clack_extension modules
// and PluginShared, MainThread and AudioProcessor (in `audio_processor.rs`).
/// The type that represents our plugin in Clack.
///
/// This is what implements the [`Plugin`] trait, where all the other subtypes are attached.
pub struct {{ struct_prefix }}Plugin;

impl Plugin for {{ struct_prefix }}Plugin {
    type AudioProcessor<'a> = {{ struct_prefix }}PluginAudioProcessor<'a>;
    type Shared<'a> = {{ struct_prefix }}PluginShared;
    type MainThread<'a> = {{ struct_prefix }}PluginMainThread<'a>;

    fn declare_extensions(
        builder: &mut PluginExtensions<Self>,
        _shared: Option<&{{ struct_prefix }}PluginShared>,
    ) {
        builder
            .register::<PluginAudioPorts>()
            .register::<PluginParams>()
            .register::<PluginState>();
    }
}

impl DefaultPluginFactory for {{ struct_prefix }}Plugin {
    fn get_descriptor() -> PluginDescriptor {
        use clack_plugin::plugin::features::*;

        PluginDescriptor::new("{{ clap_id }}", "{{ plugin_name }}")
            .with_features([AUDIO_EFFECT, STEREO])
    }

    fn new_shared(_host: HostSharedHandle<'_>) -> Result<Self::Shared<'_>, PluginError> {
        Ok({{ struct_prefix }}PluginShared {
            params: {{ struct_prefix }}Params::new(),
        })
    }

    fn new_main_thread<'a>(
        _host: HostMainThreadHandle<'a>,
        shared: &'a Self::Shared<'a>,
    ) -> Result<Self::MainThread<'a>, PluginError> {
        Ok(Self::MainThread { shared })
    }
}
