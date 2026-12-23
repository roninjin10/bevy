#[derive(Reflect)]
struct Panel<T> {
    visible: bool,
    #[reflect(ignore)]
    _stamp: i16,
    content: T,
    padding: f32,
}
#[derive(Reflect)]
struct Point(f32, #[reflect(ignore)] (), f32);

#[derive(Reflect)]
enum Action<T> {
    Idle,
    Move(f32, f32),
    Set(T),
    Tint {
        alpha: u8,
    },
    Change {
        x: u32,
        #[reflect(ignore)]
        _cache: i16,
        y: i64,
    },
    Hidden {
        #[reflect(ignore)]
        _cache: u64,
    },
}
