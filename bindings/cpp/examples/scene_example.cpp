// scene_example.cpp - drive one scene through omni::Engine and save every
// frame of the shared binding scenario (same stages and file format as
// bindings/python/examples/run_scene.py and the Rust reference in
// crates/omni-ffi/tests/ffi_parity.rs).
//
//   scene_example <scene.json> <out-dir> [--ids 4,7] [--steps 60]
//       [--move 1,0,0] [--pan 4,-2] [--zoom 1.5] [--light 0] [--intensity 3]
//
// --ids are the controlled entities (indices in the scene's entities
// array; ABI v1 cannot list them), --light is the index of the light the
// lamp stages switch (default 0; in lantern-lane and hill-corner light 0 is
// the moon), --intensity is used to switch it back on (ABI v1 has no light
// getter; pass the scene's value).
//
// Stages: set_input(id, MOVE) for every id, step STEPS -> moved;
// if lights: light LIGHT off -> lamp-off, light LIGHT on at INTENSITY -> lamp-on;
// pan -> pan; zoom -> zoom; reset -> reset; unknown-id error (engine keeps
// working) -> after-error; then explicit release by move.
// Each stage NAME writes NAME.txt (frame text), NAME.cells (raw 16-byte
// OmniCell records, little-endian) and NAME.size ("W H").
#include "omni.hpp"

#include <cstdio>
#include <cstring>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>

namespace {

std::vector<float> floats(const std::string &s) {
    std::vector<float> out;
    std::stringstream in(s);
    std::string item;
    while (std::getline(in, item, ',')) {
        if (!item.empty()) out.push_back(std::stof(item));
    }
    return out;
}

struct Args {
    std::string scene, out;
    std::vector<std::uint32_t> ids;
    std::uint32_t steps = 60;
    std::vector<float> move{1.0f, 0.0f, 0.0f};
    std::vector<float> pan{4.0f, -2.0f};
    float zoom = 1.5f;
    std::uint32_t light = 0;
    float intensity = 1.0f;
};

bool parse(int argc, char **argv, Args &a) {
    if (argc < 3) return false;
    a.scene = argv[1];
    a.out = argv[2];
    for (int i = 3; i + 1 < argc; i += 2) {
        const std::string k = argv[i], v = argv[i + 1];
        if (k == "--ids") {
            for (float f : floats(v)) a.ids.push_back(static_cast<std::uint32_t>(f));
        } else if (k == "--steps") {
            a.steps = static_cast<std::uint32_t>(std::stoul(v));
        } else if (k == "--move") {
            a.move = floats(v);
        } else if (k == "--pan") {
            a.pan = floats(v);
        } else if (k == "--zoom") {
            a.zoom = std::stof(v);
        } else if (k == "--light") {
            a.light = static_cast<std::uint32_t>(std::stoul(v));
        } else if (k == "--intensity") {
            a.intensity = std::stof(v);
        } else {
            return false;
        }
    }
    return (argc - 3) % 2 == 0 && a.move.size() == 3 && a.pan.size() == 2;
}

void write_frame(const std::string &dir, const std::string &name, const omni::Frame &f) {
    std::ofstream(dir + "/" + name + ".txt", std::ios::binary) << f.text;
    std::ofstream(dir + "/" + name + ".size", std::ios::binary)
        << f.width << ' ' << f.height << '\n';
    // OmniCell has no padding and reserved is always 0, so its memory on a
    // little-endian target is exactly the canonical record.
    std::ofstream(dir + "/" + name + ".cells", std::ios::binary)
        .write(reinterpret_cast<const char *>(f.cells.data()),
               static_cast<std::streamsize>(f.cells.size() * sizeof(OmniCell)));
}

}  // namespace

int main(int argc, char **argv) {
    Args a;
    if (!parse(argc, argv, a)) {
        std::cerr << "usage: scene_example <scene.json> <out-dir> [--ids 4,7] [--steps 60]"
                     " [--move 1,0,0] [--pan 4,-2] [--zoom 1.5] [--light 0] [--intensity 3]\n";
        return 2;
    }
    std::cout << "omni ABI header " << OMNI_ABI_VERSION << ", library " << omni_abi_version()
              << '\n';

    // Error case before any engine: a missing file.
    try {
        omni::Engine::load_path(a.out + "/does-not-exist.json");
        std::cerr << "expected an error\n";
        return 1;
    } catch (const omni::Error &e) {
        std::cout << "error case: " << e.status_name() << " (" << e.status()
                  << "): " << e.message() << '\n';
    }

    try {
        omni::Engine engine = omni::Engine::load_path(a.scene);
        auto snap = [&](const char *name) {
            engine.render();
            const omni::Frame f = engine.frame();
            write_frame(a.out, name, f);
            std::cout << "render -> " << name << " tick=" << engine.tick() << ' ' << f.width
                      << 'x' << f.height << '\n';
        };
        const std::uint32_t lights = engine.light_count();
        std::cout << "load " << a.scene << " lights=" << lights << " controlled=[";
        for (std::size_t i = 0; i < a.ids.size(); ++i) std::cout << (i ? "," : "") << a.ids[i];
        std::cout << "]\n";

        for (std::uint32_t id : a.ids) engine.set_input(id, a.move[0], a.move[1], a.move[2]);
        engine.step(a.steps);
        snap("moved");

        if (lights > 0) {
            engine.set_light(a.light, false, a.intensity);
            snap("lamp-off");
            engine.set_light(a.light, true, a.intensity);
            snap("lamp-on");
        }
        engine.pan(a.pan[0], a.pan[1]);
        snap("pan");
        engine.zoom(a.zoom);
        snap("zoom");
        engine.reset_camera();
        snap("reset");

        const std::uint64_t tick = engine.tick();
        try {
            engine.set_input(1000000u, 1.0f, 0.0f, 0.0f);
            std::cerr << "expected NOT_FOUND for an unknown object id\n";
            return 1;
        } catch (const omni::Error &e) {
            std::cout << "error case: " << e.status_name() << " (" << e.status()
                      << "): " << e.message() << '\n';
        }
        if (engine.tick() != tick) {
            std::cerr << "tick changed after a failed call\n";
            return 1;
        }
        snap("after-error");

        // Explicit release: the moved-to Engine destroys the handle at '}'.
        {
            omni::Engine owner = std::move(engine);
            std::cout << "moved: new owner valid=" << bool(owner)
                      << ", moved-from valid=" << bool(engine) << '\n';
        }
        try {
            (void)engine.tick();
            std::cerr << "expected an error after release\n";
            return 1;
        } catch (const omni::Error &e) {
            std::cout << "use after release: " << e.status_name() << ": " << e.message()
                      << '\n';
        }
        std::cout << "engine released\n";
    } catch (const omni::Error &e) {
        std::cerr << "scene_example: " << e.what() << '\n';
        return 1;
    }
    return 0;
}
