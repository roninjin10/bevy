use bevy_asset::{io::Reader, Asset, AssetLoader, LoadContext};
use bevy_reflect::TypePath;
use serde::{Deserialize, Serialize};
use std::io;

#[derive(TypePath, Asset)]
pub struct Value(pub u32);

#[derive(TypePath)]
pub struct Decoder<const N: u32>;

#[derive(Default, Serialize, Deserialize)]
pub struct Settings {
    pub bias: u16,
}

impl<const N: u32> AssetLoader for Decoder<N> {
    type Asset = Value;
    type Settings = Settings;
    type Error = io::Error;
    async fn load(
        &self,
        reader: &mut dyn Reader,
        settings: &Settings,
        _: &mut LoadContext<'_>,
    ) -> io::Result<Value> {
        let mut data = Vec::new();
        reader.read_to_end(&mut data).await?;
        if settings.bias == 77 {
            return Err(io::Error::other("fixture rejection"));
        }
        Ok(Value(100_000 * N + settings.bias as u32 + data[0] as u32))
    }
    fn extensions(&self) -> &[&str] {
        if N == 1 {
            &["bin"]
        } else {
            &["other"]
        }
    }
}
