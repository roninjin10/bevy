const std = @import("std");

pub fn build(b: *std.Build) void {
    const bevy = b.addModule("bevy", .{
        .root_source_file = b.path("zig/root.zig"),
        .target = b.standardTargetOptions(.{}),
        .optimize = b.standardOptimizeOption(.{}),
    });
    const tests = b.addTest(.{ .root_module = bevy });
    b.step("test", "Run Zig unit tests").dependOn(&b.addRunArtifact(tests).step);

    const rust = b.addSystemCommand(&.{ "rustc", "--edition=2024" });
    rust.addFileArg(b.path("zig/verify/timer.rs"));
    rust.addFileInput(b.path("crates/bevy_time/src/timer.rs"));
    rust.addFileInput(b.path("crates/bevy_time/src/stopwatch.rs"));
    rust.addArg("-o");
    const reference = b.addSystemCommand(&.{"env"});
    reference.addFileArg(rust.addOutputFileArg("timer-reference"));
    const comparison = b.addTest(.{ .root_module = b.createModule(.{
        .root_source_file = b.path("zig/verify/timer.zig"),
        .target = b.graph.host,
        .imports = &.{.{ .name = "bevy", .module = bevy }},
    }) });
    comparison.root_module.addAnonymousImport("trace", .{ .root_source_file = reference.captureStdOut(.{}) });
    b.step("parity", "Compare the Zig port with upstream Rust").dependOn(&b.addRunArtifact(comparison).step);
}
