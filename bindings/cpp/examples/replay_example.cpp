// replay_example.cpp - Case B replay (B5): replay a pose-target script
// (`omni-pose-targets 1`, written by examples/case_b_follow.rs) through
// omni::Engine and save every snapshot. Same stages and file format as
// bindings/python/examples/replay_targets.py and the Rust reference in
// crates/omni-ffi/tests/ffi_replay.rs (see its header for the stages);
// bindings/python/replay3.sh compares all three.
//
//   replay_example <scene.json> <targets> <out-dir> [--every 60]
//       [--lamp I X Y Z] [--mounted M] [--static S]
//
// Each snapshot NAME writes NAME.txt, NAME.cells (raw 16-byte OmniCell
// records, little-endian) and NAME.size ("W H"). Needs ABI v1 revision 1.
#include "omni.hpp"

#include <cstdio>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>

namespace {

struct Target {
    unsigned long long step;
    std::uint32_t object;
    float x, y, z, yaw;
};

bool read_targets(const std::string &path, std::vector<Target> &out) {
    std::ifstream in(path, std::ios::binary);
    std::string line;
    if (!std::getline(in, line) || line.rfind("omni-pose-targets 1", 0) != 0) return false;
    while (std::getline(in, line)) {
        if (line.empty() || line[0] == '#') continue;
        std::istringstream f(line);
        std::string s, o, x, y, z, w;
        if (!(f >> s >> o >> x >> y >> z >> w)) return false;
        // strtof: the decimal reads back to the exact f32 the script wrote.
        out.push_back({std::strtoull(s.c_str(), nullptr, 10),
                       static_cast<std::uint32_t>(std::strtoul(o.c_str(), nullptr, 10)),
                       std::strtof(x.c_str(), nullptr), std::strtof(y.c_str(), nullptr),
                       std::strtof(z.c_str(), nullptr), std::strtof(w.c_str(), nullptr)});
    }
    return true;
}

void write_frame(const std::string &dir, const std::string &name, const omni::Frame &f) {
    std::ofstream(dir + "/" + name + ".txt", std::ios::binary) << f.text;
    std::ofstream(dir + "/" + name + ".size", std::ios::binary)
        << f.width << ' ' << f.height << '\n';
    std::ofstream(dir + "/" + name + ".cells", std::ios::binary)
        .write(reinterpret_cast<const char *>(f.cells.data()),
               static_cast<std::streamsize>(f.cells.size() * sizeof(OmniCell)));
}

}  // namespace

int main(int argc, char **argv) {
    if (argc < 4) {
        std::cerr << "usage: replay_example <scene.json> <targets> <out-dir> [--every 60]"
                     " [--lamp I X Y Z] [--mounted M] [--static S]\n";
        return 2;
    }
    const std::string scene = argv[1], targets_path = argv[2], out = argv[3];
    unsigned long long every = 60;
    bool lamp = false, has_mounted = false, has_static = false;
    std::uint32_t lamp_i = 0, mounted = 0, static_obj = 0;
    float lx = 0, ly = 0, lz = 0;
    for (int i = 4; i < argc; ++i) {
        const std::string k = argv[i];
        if (k == "--every" && i + 1 < argc) {
            every = std::strtoull(argv[++i], nullptr, 10);
        } else if (k == "--lamp" && i + 4 < argc) {
            lamp = true;
            lamp_i = static_cast<std::uint32_t>(std::strtoul(argv[++i], nullptr, 10));
            lx = std::strtof(argv[++i], nullptr);
            ly = std::strtof(argv[++i], nullptr);
            lz = std::strtof(argv[++i], nullptr);
        } else if (k == "--mounted" && i + 1 < argc) {
            has_mounted = true;
            mounted = static_cast<std::uint32_t>(std::strtoul(argv[++i], nullptr, 10));
        } else if (k == "--static" && i + 1 < argc) {
            has_static = true;
            static_obj = static_cast<std::uint32_t>(std::strtoul(argv[++i], nullptr, 10));
        } else {
            std::cerr << "replay_example: bad argument " << k << '\n';
            return 2;
        }
    }
    std::vector<Target> targets;
    if (!read_targets(targets_path, targets) || targets.empty() || every == 0) {
        std::cerr << "replay_example: bad target script " << targets_path << '\n';
        return 2;
    }
    const unsigned long long steps = targets.back().step + 1;
    std::cout << "omni ABI " << omni_abi_version() << " revision " << omni_abi_revision()
              << "; " << targets.size() << " targets, " << steps << " steps\n";

    auto expect = [](omni_status want, const char *what, auto &&f) {
        try {
            f();
        } catch (const omni::Error &e) {
            std::cout << "error case " << what << ": " << e.status_name() << ": " << e.message()
                      << '\n';
            return e.status() == want;
        }
        std::cerr << "expected " << omni_status_name(want) << " for " << what << '\n';
        return false;
    };

    try {
        omni::Engine engine = omni::Engine::load_path(scene);
        auto snap = [&](const std::string &name) {
            engine.render();
            write_frame(out, name, engine.frame());
        };
        snap("r00000");
        std::size_t next = 0;
        char name[32];
        for (unsigned long long k = 0; k < steps; ++k) {
            while (next < targets.size() && targets[next].step == k) {
                const Target &t = targets[next++];
                engine.set_pose_target(t.object, t.x, t.y, t.z, t.yaw);
            }
            engine.step(1);
            if ((k + 1) % every == 0 || k + 1 == steps) {
                std::snprintf(name, sizeof name, "r%05llu", k + 1);
                snap(name);
            }
        }
        if (lamp) {
            engine.set_light_pos(lamp_i, lx, ly, lz);
            snap("lamp-moved");
        }
        const std::uint64_t tick = engine.tick();
        bool ok = true;
        if (has_mounted) {
            ok &= expect(OMNI_E_INVALID_ARG, "mounted light move",
                         [&] { engine.set_light_pos(mounted, 0, 0, 0); });
        }
        if (has_static) {
            ok &= expect(OMNI_E_INVALID_ARG, "static pose target",
                         [&] { engine.set_pose_target(static_obj, 0, 0, 0, 0); });
        }
        ok &= expect(OMNI_E_NOT_FOUND, "unknown object",
                     [&] { engine.set_pose_target(1000000u, 0, 0, 0, 0); });
        if (!ok || engine.tick() != tick) {
            std::cerr << "error cases failed or changed the state\n";
            return 1;
        }
        snap("after-error");
        {
            omni::Engine owner = std::move(engine);  // released at '}'
        }
        if (!expect(OMNI_E_NULL, "use after release", [&] { (void)engine.tick(); })) return 1;
        std::cout << "engine released; " << steps << " steps replayed\n";
    } catch (const omni::Error &e) {
        std::cerr << "replay_example: " << e.what() << '\n';
        return 1;
    }
    return 0;
}
