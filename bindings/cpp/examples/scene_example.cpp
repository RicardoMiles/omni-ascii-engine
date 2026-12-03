// scene_example.cpp - drive one scene through omni::Engine and save every
// frame of a fixed scenario for the Rust/C++(/Python) parity check.
//
//   scene_example <scene.json> <controlled-object-id> <steps> <out-dir>
//
// Scenario (identical in crates/omni-ffi/tests/ffi_parity.rs):
//   0-start    after load
//   1-moved    step N, set_input(obj, 1, 0.5, 0), step N, render
//   2-lamp-off light 0 off (only if the scene has lights), render
//   3-lamp-on  light 0 on at intensity 2 (only if lights), render
//   4-panzoom  pan(4, -2), zoom(1.25), render
//   5-reset    camera reset, render
// For each stage it writes <out>/cpp-<stage>.txt (frame text) and
// <out>/cpp-<stage>.cells (size plus every cell: glyph, fg, bg, object,
// depth bits). It also shows an error case and explicit release.
#include "omni.hpp"

#include <cinttypes>
#include <cstdio>
#include <cstring>
#include <fstream>
#include <iostream>
#include <string>

namespace {

void write_frame(const std::string &dir, const std::string &stage, const omni::Frame &f) {
    {
        std::ofstream t(dir + "/cpp-" + stage + ".txt", std::ios::binary);
        t << f.text;
    }
    std::ofstream c(dir + "/cpp-" + stage + ".cells", std::ios::binary);
    c << "omni-cells v1 " << f.width << ' ' << f.height << '\n';
    char line[96];
    for (const OmniCell &cell : f.cells) {
        std::uint32_t bits = 0;
        std::memcpy(&bits, &cell.depth, sizeof bits);
        std::snprintf(line, sizeof line, "%u %02x%02x%02x %02x%02x%02x %" PRIu32 " %08" PRIx32 "\n",
                      unsigned(cell.glyph), cell.fg[0], cell.fg[1], cell.fg[2], cell.bg[0],
                      cell.bg[1], cell.bg[2], cell.object, bits);
        c << line;
    }
}

}  // namespace

int main(int argc, char **argv) {
    if (argc != 5) {
        std::cerr << "usage: scene_example <scene.json> <object-id> <steps> <out-dir>\n";
        return 2;
    }
    const std::string scene = argv[1];
    const auto object = static_cast<std::uint32_t>(std::stoul(argv[2]));
    const auto steps = static_cast<std::uint32_t>(std::stoul(argv[3]));
    const std::string out = argv[4];

    std::cout << "omni ABI header " << OMNI_ABI_VERSION << ", library " << omni_abi_version() << '\n';

    // Error case: a missing file is reported as omni::Error, no engine made.
    try {
        omni::Engine::load_path(out + "/does-not-exist.json");
        std::cerr << "expected an error\n";
        return 1;
    } catch (const omni::Error &e) {
        std::cout << "expected error: " << e.status_name() << " (" << e.status() << "): "
                  << e.message() << '\n';
    }

    try {
        omni::Engine engine = omni::Engine::load_path(scene);
        auto [w, h] = engine.frame_size();
        const std::uint32_t lights = engine.light_count();
        std::cout << "loaded " << scene << ": " << w << "x" << h << " cells, " << lights
                  << " lights\n";
        write_frame(out, "0-start", engine.frame());

        engine.step(steps);
        engine.set_input(object, 1.0f, 0.5f, 0.0f);
        engine.step(steps);
        engine.render();
        write_frame(out, "1-moved", engine.frame());

        if (lights > 0) {
            engine.set_light(0, false, 1.0f);
        }
        engine.render();
        write_frame(out, "2-lamp-off", engine.frame());

        if (lights > 0) {
            engine.set_light(0, true, 2.0f);
        }
        engine.render();
        write_frame(out, "3-lamp-on", engine.frame());

        engine.pan(4.0f, -2.0f);
        engine.zoom(1.25f);
        engine.render();
        write_frame(out, "4-panzoom", engine.frame());

        engine.reset_camera();
        engine.render();
        write_frame(out, "5-reset", engine.frame());

        std::cout << "tick " << engine.tick() << ", frames written to " << out << '\n';

        // Recoverable error on a live engine: unknown object id.
        try {
            engine.set_input(0xFFFFFFF0u, 1.0f, 0.0f);
        } catch (const omni::Error &e) {
            std::cout << "expected error: " << e.status_name() << ": " << e.message() << '\n';
        }

        // Explicit release: moving into a scope-local engine destroys it there.
        {
            omni::Engine released = std::move(engine);
            std::cout << "moved-from engine valid: " << (engine ? "yes" : "no") << '\n';
        }
        std::cout << "engine released\n";
    } catch (const omni::Error &e) {
        std::cerr << "scene_example: " << e.what() << '\n';
        return 1;
    }
    return 0;
}
