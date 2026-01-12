use crate::boilerplate::{{ struct_prefix }}PluginMainThread;
use crate::boilerplate::{{ struct_prefix }}PluginShared;
use clack_plugin::prelude::*;

/// Our plugin's audio processor. It lives in the audio thread.
///
/// It receives parameter events, and process a stereo audio signal by operating on the given audio buffer.
pub struct {{ struct_prefix }}PluginAudioProcessor<'a> {
    /// A reference to the plugin's shared data.
    pub(crate) shared: &'a {{ struct_prefix }}PluginShared,
}

impl<'a> PluginAudioProcessor<'a, {{ struct_prefix }}PluginShared, {{ struct_prefix }}PluginMainThread<'a>>
    for {{ struct_prefix }}PluginAudioProcessor<'a>
{
    fn activate(
        _host: HostAudioProcessorHandle<'a>,
        _main_thread: &mut {{ struct_prefix }}PluginMainThread,
        shared: &'a {{ struct_prefix }}PluginShared,
        _audio_config: PluginAudioConfiguration,
    ) -> Result<Self, PluginError> {
        // This is where we would allocate intermediate buffers and such if we needed them.
        Ok(Self { shared })
    }

    fn process(
        &mut self,
        _process: Process,
        mut audio: Audio,
        events: Events,
    ) -> Result<ProcessStatus, PluginError> {
        // First, we have to make a few sanity checks.
        // We want at least a single input/output port pair, which contains channels of `f32`
        // audio sample data.
        let mut port_pair = audio
            .port_pair(0)
            .ok_or(PluginError::Message("No input/output ports found"))?;

        let mut output_channels = port_pair
            .channels()?
            .into_f32()
            .ok_or(PluginError::Message("Expected f32 input/output"))?;

        let mut channel_buffers = [None, None];

        // Extract the buffer slices that we need, while making sure they are paired correctly and
        // check for either in-place or separate buffers.
        for (pair, buf) in output_channels.iter_mut().zip(&mut channel_buffers) {
            *buf = match pair {
                ChannelPair::InputOnly(_) => None,
                ChannelPair::OutputOnly(_) => None,
                ChannelPair::InPlace(b) => Some(b),
                ChannelPair::InputOutput(i, o) => {
                    o.copy_from_slice(i);
                    Some(o)
                }
            }
        }

        // Now let's process the audio, while splitting the processing in batches between each
        // sample-accurate event.

        for event_batch in events.input.batch() {
            // Process all param events in this batch
            for event in event_batch.events() {
                self.shared.params.handle_event(event)
            }

            // Get the volume value after all parameter changes have been handled.
            let volume = self.shared.params.get_volume();

            if let Some(Some(left_buf)) = channel_buffers.get_mut(0) {
                for sample in left_buf.iter_mut() {
                    *sample *= volume;
                }
            }

            if let Some(Some(right_buf)) = channel_buffers.get_mut(1) {
                for sample in right_buf.iter_mut() {
                    *sample *= volume;
                }
            }
        }

        Ok(ProcessStatus::ContinueIfNotQuiet)
    }
}
