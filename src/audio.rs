use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

pub fn start_audio_stream<F>(mut callback: F)
where
    F: FnMut(&[f32]) + Send + 'static,
{
    let host = cpal::default_host();

let device = host
    .input_devices()
    .unwrap()
    .find(|d| {
        d.name()
            .map(|name| name.contains("pipewire"))
            .unwrap_or(false)
    })
    .expect("pipewire device not found");
println!("Using device: {}", device.name().unwrap());

    let config = device.default_input_config().unwrap();

    let stream = device
        .build_input_stream(
            &config.into(),
            move |data: &[f32], _| {
                callback(data);
            },
            |_| {},
            None,
        )
        .unwrap();

    stream.play().unwrap();

    std::thread::park(); // keep alive
}