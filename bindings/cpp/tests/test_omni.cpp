// test_omni.cpp - C++ checks of the C ABI v1 and the omni.hpp RAII wrapper,
// run against the real libomni_ffi.
//
//   test_omni <path/to/spatial-test.json>
//
// Covers ABI version and OmniCell layout, error statuses and messages,
// too-small buffers, move semantics, destruction and recovery.
#include "omni.hpp"

#include <cmath>
#include <cstddef>
#include <cstdio>
#include <cstring>
#include <limits>
#include <string>
#include <type_traits>
#include <vector>

namespace {

int failures = 0;
int checks = 0;

#define CHECK(cond)                                                              \
    do {                                                                         \
        ++checks;                                                                \
        if (!(cond)) {                                                           \
            ++failures;                                                          \
            std::fprintf(stderr, "%s:%d: CHECK failed: %s\n", __FILE__, __LINE__, \
                         #cond);                                                 \
        }                                                                        \
    } while (0)

template <class F>
omni_status status_of(F &&f) {
    try {
        f();
    } catch (const omni::Error &e) {
        return e.status();
    }
    return OMNI_OK;
}

constexpr std::uint32_t kPlayer = 4;  // spatial-test.json "player-on-deck"

void test_abi_and_layout() {
    CHECK(omni_abi_version() == OMNI_ABI_VERSION);
    CHECK(sizeof(OmniCell) == 16);
    CHECK(alignof(OmniCell) == 4);
    CHECK(offsetof(OmniCell, glyph) == 0);
    CHECK(offsetof(OmniCell, fg) == 1);
    CHECK(offsetof(OmniCell, bg) == 4);
    CHECK(offsetof(OmniCell, reserved) == 7);
    CHECK(offsetof(OmniCell, object) == 8);
    CHECK(offsetof(OmniCell, depth) == 12);
    CHECK(std::string(omni_status_name(OMNI_E_SCENE)) == "OMNI_E_SCENE");
    CHECK(std::string(omni_status_name(4242)) == "OMNI_E_UNKNOWN");
    static_assert(!std::is_copy_constructible<omni::Engine>::value, "move-only");
    static_assert(!std::is_copy_assignable<omni::Engine>::value, "move-only");
    static_assert(std::is_nothrow_move_constructible<omni::Engine>::value, "noexcept move");
    static_assert(std::is_nothrow_move_assignable<omni::Engine>::value, "noexcept move");
}

void test_load_errors(const std::string &scene) {
    try {
        omni::Engine::load_path("/no/such/dir/scene.json");
        CHECK(false);
    } catch (const omni::Error &e) {
        CHECK(e.status() == OMNI_E_IO);
        CHECK(e.message().find("/no/such/dir/scene.json") != std::string::npos);
        CHECK(std::string(e.what()).rfind("OMNI_E_IO: ", 0) == 0);
    }
    CHECK(status_of([] { omni::Engine::load_path(""); }) == OMNI_E_INVALID_ARG);
    CHECK(status_of([] { omni::Engine::load_json("{not json"); }) == OMNI_E_SCENE);
    CHECK(status_of([] { omni::Engine::load_json("\xc3\x28"); }) == OMNI_E_INVALID_ARG);
    CHECK(status_of([] { omni::Engine::load_json(R"({"schema":"x","version":1})"); }) ==
          OMNI_E_SCENE);

    // Raw C: null arguments, *out cleared on failure.
    OmniEngine *raw = reinterpret_cast<OmniEngine *>(&raw);  // non-null sentinel, never used
    CHECK(omni_engine_load_scene_path(nullptr, &raw) == OMNI_E_NULL);
    CHECK(raw == nullptr);
    CHECK(omni_engine_load_scene_path(scene.c_str(), nullptr) == OMNI_E_NULL);
    CHECK(omni_engine_load_scene_json(nullptr, 0, &raw) == OMNI_E_NULL);
    CHECK(omni::last_error_message() == "json is null");

    // A v2 scene with an inline light loads through JSON; the light is
    // addressable and a bad intensity is rejected without breaking it.
    const char *v2 = R"({"schema":"omni-scene","version":2,"name":"lamp","world":{"min":[0,0,-1],"max":[8,8,4]},
        "palette":["#000000","#ffffff"],"materials":[{"id":"m","top":{"glyph":"#","fg":1,"bg":0},
            "side_x":{"glyph":"|","fg":1,"bg":0},"side_y":{"glyph":"=","fg":1,"bg":0}}],
        "entities":[{"id":"floor","material":"m","min":[0,0,-1],"max":[8,8,0]}],
        "lights":[{"pos":[4,4,3],"color":"#ffcc88","intensity":2,"radius":6}]})";
    omni::Engine lamp = omni::Engine::load_json(v2);
    CHECK(lamp.light_count() == 1);
    lamp.set_light(0, false, 2.0f);
    CHECK(status_of([&] { lamp.set_light(0, true, 99.0f); }) == OMNI_E_INVALID_ARG);
    CHECK(status_of([&] { lamp.set_light(0, true, std::nanf("")); }) == OMNI_E_INVALID_ARG);
    CHECK(status_of([&] { lamp.set_light(1, true, 1.0f); }) == OMNI_E_NOT_FOUND);
    lamp.set_light(0, true, 2.0f);
    lamp.render();
    CHECK(!lamp.text().empty());
}

void test_bad_arguments_and_recovery(const std::string &scene) {
    omni::Engine e = omni::Engine::load_path(scene);
    const std::string before = e.text();
    CHECK(status_of([&] { e.set_input(9999, 1, 0); }) == OMNI_E_NOT_FOUND);
    CHECK(status_of([&] { e.set_input(0, 1, 0); }) == OMNI_E_INVALID_ARG);  // static ground
    CHECK(status_of([&] { e.set_input(kPlayer, std::nanf(""), 0); }) == OMNI_E_INVALID_ARG);
    CHECK(status_of([&] { e.pan(std::numeric_limits<float>::infinity(), 0); }) ==
          OMNI_E_INVALID_ARG);
    CHECK(status_of([&] { e.zoom(0.0f); }) == OMNI_E_INVALID_ARG);
    CHECK(status_of([&] { e.zoom(std::nanf("")); }) == OMNI_E_INVALID_ARG);
    CHECK(e.light_count() == 0);
    CHECK(status_of([&] { e.set_light(0, true, 1.0f); }) == OMNI_E_NOT_FOUND);
    // Still usable, nothing changed.
    e.render();
    CHECK(e.text() == before);
    e.set_input(kPlayer, 1, 0);
    e.step(30);
    e.render();
    CHECK(e.tick() == 30);
    CHECK(e.text() != before);
}

void test_buffers(const std::string &scene) {
    omni::Engine e = omni::Engine::load_path(scene);
    auto [w, h] = e.frame_size();
    CHECK(w == 160 && h == 90);
    const std::string text = e.text();
    CHECK(text.size() == std::size_t(w) * h + h);

    std::vector<std::uint8_t> small(text.size() - 1, 0xAA);
    std::size_t needed = 0;
    CHECK(omni_engine_frame_read_text(e.raw(), small.data(), small.size(), &needed) ==
          OMNI_E_BUFFER_TOO_SMALL);
    CHECK(needed == text.size());
    bool untouched = true;
    for (auto b : small) untouched = untouched && b == 0xAA;
    CHECK(untouched);

    OmniCell sentinel{};
    sentinel.glyph = '#';
    sentinel.object = 77;
    std::vector<OmniCell> cells(10, sentinel);
    std::size_t written = 0;
    CHECK(omni_engine_frame_read_cells(e.raw(), cells.data(), cells.size(), &written) ==
          OMNI_E_BUFFER_TOO_SMALL);
    CHECK(written == std::size_t(w) * h);
    untouched = true;
    for (const auto &c : cells) untouched = untouched && std::memcmp(&c, &sentinel, sizeof c) == 0;
    CHECK(untouched);

    // Cells agree with text, empties are +inf / UINT32_MAX.
    const omni::Frame f = e.frame();
    bool agree = true, empties_ok = true, any_object = false;
    for (std::uint16_t row = 0; row < h; ++row) {
        for (std::uint16_t col = 0; col < w; ++col) {
            const OmniCell &c = f.at(col, row);
            agree = agree && char(c.glyph) == f.text[std::size_t(row) * (w + 1) + col];
            if (c.object == UINT32_MAX) {
                empties_ok = empties_ok && std::isinf(c.depth) && c.depth > 0;
            } else {
                any_object = true;
                empties_ok = empties_ok && std::isfinite(c.depth);
            }
            CHECK(c.reserved == 0);
        }
    }
    CHECK(agree);
    CHECK(empties_ok);
    CHECK(any_object);
}

void test_move_and_destroy(const std::string &scene) {
    omni::Engine a = omni::Engine::load_path(scene);
    OmniEngine *raw = a.raw();
    omni::Engine b = std::move(a);  // move construct
    CHECK(!a);
    CHECK(b && b.raw() == raw);
    // Moved-from use is a defined error, not a crash.
    try {
        a.render();
        CHECK(false);
    } catch (const omni::Error &e) {
        CHECK(e.status() == OMNI_E_NULL);
        CHECK(e.message() == "engine is null");
    }
    CHECK(status_of([&] { (void)a.text(); }) == OMNI_E_NULL);

    omni::Engine c = omni::Engine::load_path(scene);
    c = std::move(b);  // move assign: c's old engine destroyed, b's taken
    CHECK(!b && c.raw() == raw);
    omni::Engine &alias = c;
    c = std::move(alias);  // self-move keeps the handle
    CHECK(c.raw() == raw);
    c.step(1);
    CHECK(c.tick() == 1);

    // Repeated create/render/destroy; each Engine frees once in its destructor.
    for (int i = 0; i < 100; ++i) {
        omni::Engine e = omni::Engine::load_path(scene);
        e.step(1);
        e.render();
    }
    omni_engine_destroy(nullptr);  // null-safe
}

void test_determinism(const std::string &scene) {
    auto run = [&] {
        omni::Engine e = omni::Engine::load_path(scene);
        e.set_input(kPlayer, 1, 0.5f);
        e.step(90);
        e.render();
        return e.frame();
    };
    omni::Frame x = run(), y = run();
    CHECK(x.text == y.text);
    CHECK(x.cells.size() == y.cells.size() &&
          std::memcmp(x.cells.data(), y.cells.data(), x.cells.size() * sizeof(OmniCell)) == 0);
}

// ABI v1 revision 1 (ADR 0007): pose target and entity pose on a v3 scene.
void test_pose_revision_1() {
    CHECK(omni_abi_revision() == OMNI_ABI_REVISION);
    CHECK(sizeof(OmniPose) == 16);
    const char *json = R"({"schema": "omni-scene", "version": 3, "name": "cpp-pose",
      "world": {"min": [-20, -20, -1], "max": [20, 20, 6]}, "palette": ["#000000", "#ffffff"],
      "materials": [{"id": "m", "top": {"glyph": "#", "fg": 1, "bg": 0},
        "side_x": {"glyph": "|", "fg": 1, "bg": 0}, "side_y": {"glyph": "-", "fg": 1, "bg": 0}}],
      "entities": [
        {"id": "ground", "material": "m", "min": [-20, -20, -1], "max": [20, 20, 0], "kind": "decor"},
        {"id": "car", "material": "m", "min": [-2, -1, 0], "max": [2, 1, 1],
         "motion": {"type": "driven", "speed": 3, "turn_rate_deg": 90}}]})";
    omni::Engine e = omni::Engine::load_json(json);
    OmniPose p = e.entity_pose(1);
    CHECK(p.x == 0.0f && p.y == 0.0f && p.yaw == 0.0f);
    e.set_pose_target(1, 0.0f, 3.0f, 0.0f, 1.5707964f);
    e.step(120);
    p = e.entity_pose(1);
    CHECK(std::fabs(p.y - 3.0f) < 1e-3f);
    CHECK(std::fabs(p.yaw - 1.5707964f) < 1e-3f);
    CHECK(status_of([&] { e.set_pose_target(0, 0, 0, 0, 0); }) == OMNI_E_INVALID_ARG);
    CHECK(status_of([&] { e.set_pose_target(9, 0, 0, 0, 0); }) == OMNI_E_NOT_FOUND);
    CHECK(status_of([&] { (void)e.entity_pose(9); }) == OMNI_E_NOT_FOUND);
    CHECK(omni_engine_entity_pose(e.raw(), 1, nullptr) == OMNI_E_NULL);
    CHECK(status_of([&] { e.set_light_pos(0, 0, 0, 0); }) == OMNI_E_NOT_FOUND);  // no lights
}

}  // namespace

int main(int argc, char **argv) {
    if (argc != 2) {
        std::fprintf(stderr, "usage: test_omni <spatial-test.json>\n");
        return 2;
    }
    const std::string scene = argv[1];
    try {
        test_abi_and_layout();
        test_load_errors(scene);
        test_bad_arguments_and_recovery(scene);
        test_buffers(scene);
        test_move_and_destroy(scene);
        test_determinism(scene);
        test_pose_revision_1();
    } catch (const std::exception &e) {
        std::fprintf(stderr, "unexpected exception: %s\n", e.what());
        return 1;
    }
    std::printf("%d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
