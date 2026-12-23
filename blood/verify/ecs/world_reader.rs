use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{
    io::{memory::MemoryAssetReader, AssetSourceBuilder, AssetSourceId},
    AssetApp, AssetPlugin, AssetServer,
};
use bevy_reflect::{Reflect, TypeRegistry};
use bevy_world_serialization::serde::WorldDeserializer;
use serde::de::DeserializeSeed;

#[derive(Reflect)]
#[type_path = "game"]
struct Limits {
    n: u8,
    delta: i16,
    flag: bool,
}

fn main() {
    let mut app = App::new();
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(|| Box::new(MemoryAssetReader::default())),
    )
    .add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
    let mut server = app.world().resource::<AssetServer>().clone();
    let mut r = TypeRegistry::new();
    r.register::<Limits>();
    let mut check = |text: &str| {
        let ok = ron::de::Deserializer::from_str(text).is_ok_and(|mut de| {
            WorldDeserializer {
                type_registry: &r,
                load_from_path: &mut server,
            }
            .deserialize(&mut de)
            .is_ok()
        });
        println!("{}{}", u8::from(ok), text);
    };
    for text in [
        "(entities:{},resources:{})",
        "World(resources:{},entities:{})",
        "(resources:{})",
        "(entities:{})",
        "()",
        "(entities:{},entities:{},resources:{})",
        "(entities:{},extra:{},resources:{})",
        "(entities:[],resources:{})",
        "(resources:{\"u8\":1,\"u8\":2},entities:{})",
        "(resources:{\"absent\":2},entities:{})",
        "(resources:{},entities:{\"2v0\":(components:{}),\"2v0\":(components:{})})",
        "(resources:{},entities:{\"2v0\":(components:{\"u8\":2,\"u8\":3})})",
    ] {
        check(text);
    }
    for entity in [
        "\"2v0\"",
        "\"4294967294v3\"",
        "\"4294967295v3\"",
        "\"1v4294967296\"",
        "\"PLACEHOLDER\"",
        "\"invalid\"",
        "2",
    ] {
        for row in [
            "(components:{})",
            "Entity(components:{})",
            "(components:{\"u32\":4})",
            "()",
            "(components:[])",
            "(unknown:{})",
        ] {
            check(&format!("(resources:{{}},entities:{{{entity}:{row}}})"));
        }
    }
    for payload in [
        "(n:255,flag:false,delta:-32768)",
        "(n:7)",
        "()",
        "(unknown:2)",
        "(flag:7)",
        "(n:256)",
        "(delta:-32769)",
        "(n:4,n:5)",
        "(delta:1.5)",
        "(n:-1)",
        "Limits(n:1)",
        "Bad(n:1)",
    ] {
        check(&format!(
            "(resources:{{\"game::Limits\":{payload}}},entities:{{}})"
        ));
    }
}
