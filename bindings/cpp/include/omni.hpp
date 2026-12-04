// omni.hpp - C++17 RAII wrapper over the Omni ASCII Engine C ABI v1 (omni.h).
//
// omni::Engine owns one OmniEngine* and is move-only: a move transfers the
// handle, the destructor destroys it once, and a moved-from Engine holds
// null, so any call on it throws omni::Error with status OMNI_E_NULL.
// Every failing C call throws omni::Error carrying the status code and the
// library's thread-local message. Nothing is rendered here; all work runs
// in the Rust core.
#ifndef OMNI_HPP
#define OMNI_HPP

#include "omni.h"

#include <cstddef>
#include <cstdint>
#include <stdexcept>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

namespace omni {

/// A failed C ABI call: status code plus the library's error message.
class Error : public std::runtime_error {
public:
    Error(omni_status status, const std::string &message)
        : std::runtime_error(std::string(omni_status_name(status)) + ": " + message),
          status_(status), message_(message) {}

    omni_status status() const noexcept { return status_; }
    const char *status_name() const noexcept { return omni_status_name(status_); }
    /// Message from omni_last_error_message, without the status prefix.
    const std::string &message() const noexcept { return message_; }

private:
    omni_status status_;
    std::string message_;
};

/// This thread's last error message from the library.
inline std::string last_error_message() {
    std::size_t needed = 0;
    omni_last_error_message(nullptr, 0, &needed);
    std::string buf(needed, '\0');
    if (omni_last_error_message(buf.data(), buf.size(), &needed) != OMNI_OK) {
        return {};
    }
    buf.resize(needed > 0 ? needed - 1 : 0);  // drop the NUL
    return buf;
}

/// Throws omni::Error unless `status` is OMNI_OK.
inline void check(omni_status status) {
    if (status != OMNI_OK) {
        throw Error(status, last_error_message());
    }
}

/// Throws unless the loaded library speaks the ABI this header was built for.
inline void require_abi() {
    if (omni_abi_version() != OMNI_ABI_VERSION) {
        throw Error(OMNI_E_INVALID_ARG,
                    "library ABI " + std::to_string(omni_abi_version()) + ", header ABI " +
                        std::to_string(OMNI_ABI_VERSION));
    }
}

/// Throws Error(OMNI_E_UNIMPLEMENTED) unless the library reports ABI v1
/// revision 1 or later (pose calls, ADR 0007).
inline void need_revision_1() {
    if (omni_abi_revision() < 1) {
        throw Error(OMNI_E_UNIMPLEMENTED, "pose calls need omni-ffi ABI revision 1");
    }
}

/// A copied frame: size, every cell, and the text form.
struct Frame {
    std::uint16_t width = 0;
    std::uint16_t height = 0;
    std::vector<OmniCell> cells;  ///< row-major, width * height
    std::string text;             ///< rows joined by '\n' (one after each row)

    const OmniCell &at(std::uint16_t col, std::uint16_t row) const {
        return cells.at(static_cast<std::size_t>(row) * width + col);
    }
};

/// Owner of one engine (scene + simulation + camera + last frame).
class Engine {
public:
    /// Loads a scene file, resolving its asset libraries.
    static Engine load_path(const std::string &path) {
        require_abi();
        OmniEngine *raw = nullptr;
        check(omni_engine_load_scene_path(path.c_str(), &raw));
        return Engine(raw);
    }

    /// Loads a scene from JSON text (asset libraries are not resolved).
    static Engine load_json(std::string_view json) {
        require_abi();
        OmniEngine *raw = nullptr;
        check(omni_engine_load_scene_json(reinterpret_cast<const std::uint8_t *>(json.data()),
                                          json.size(), &raw));
        return Engine(raw);
    }

    Engine(const Engine &) = delete;
    Engine &operator=(const Engine &) = delete;

    Engine(Engine &&other) noexcept : raw_(std::exchange(other.raw_, nullptr)) {}

    Engine &operator=(Engine &&other) noexcept {
        if (this != &other) {
            omni_engine_destroy(raw_);
            raw_ = std::exchange(other.raw_, nullptr);
        }
        return *this;
    }

    ~Engine() { omni_engine_destroy(raw_); }

    /// False after a move-from.
    explicit operator bool() const noexcept { return raw_ != nullptr; }
    /// Borrowed raw handle; stays owned by this Engine.
    OmniEngine *raw() const noexcept { return raw_; }

    void step(std::uint32_t steps = 1) { check(omni_engine_step(raw_, steps)); }

    std::uint64_t tick() const {
        std::uint64_t t = 0;
        check(omni_engine_tick(raw_, &t));
        return t;
    }

    void set_input(std::uint32_t object, float x, float y, float z = 0.0f) {
        check(omni_engine_set_input(raw_, object, x, y, z));
    }

    // ABI v1 revision 1 (ADR 0007). Throws Error(OMNI_E_UNIMPLEMENTED) on an
    // older library that reports revision 0.
    void set_pose_target(std::uint32_t object, float x, float y, float z, float yaw) {
        need_revision_1();
        check(omni_engine_set_pose_target(raw_, object, x, y, z, yaw));
    }

    void set_light_pos(std::uint32_t index, float x, float y, float z) {
        need_revision_1();
        check(omni_engine_light_set_pos(raw_, index, x, y, z));
    }

    OmniPose entity_pose(std::uint32_t object) const {
        need_revision_1();
        OmniPose p{};
        check(omni_engine_entity_pose(raw_, object, &p));
        return p;
    }

    void pan(float dx_cells, float dy_cells) { check(omni_engine_camera_pan(raw_, dx_cells, dy_cells)); }
    void zoom(float factor) { check(omni_engine_camera_zoom(raw_, factor)); }
    void reset_camera() { check(omni_engine_camera_reset(raw_)); }

    std::uint32_t light_count() const {
        std::uint32_t n = 0;
        check(omni_engine_light_count(raw_, &n));
        return n;
    }

    void set_light(std::uint32_t index, bool enabled, float intensity) {
        check(omni_engine_light_set(raw_, index, enabled ? 1 : 0, intensity));
    }

    void render() { check(omni_engine_render(raw_)); }

    std::pair<std::uint16_t, std::uint16_t> frame_size() const {
        std::uint16_t w = 0, h = 0;
        check(omni_engine_frame_size(raw_, &w, &h));
        return {w, h};
    }

    std::vector<OmniCell> cells() const {
        std::size_t n = 0;
        omni_status s = omni_engine_frame_read_cells(raw_, nullptr, 0, &n);
        if (s != OMNI_E_BUFFER_TOO_SMALL) {
            check(s);
        }
        std::vector<OmniCell> out(n);
        check(omni_engine_frame_read_cells(raw_, out.data(), out.size(), &n));
        return out;
    }

    std::string text() const {
        std::size_t n = 0;
        omni_status s = omni_engine_frame_read_text(raw_, nullptr, 0, &n);
        if (s != OMNI_E_BUFFER_TOO_SMALL) {
            check(s);
        }
        std::string out(n, '\0');
        check(omni_engine_frame_read_text(raw_, reinterpret_cast<std::uint8_t *>(out.data()),
                                          out.size(), &n));
        return out;
    }

    /// Copies the last rendered frame.
    Frame frame() const {
        Frame f;
        auto [w, h] = frame_size();
        f.width = w;
        f.height = h;
        f.cells = cells();
        f.text = text();
        return f;
    }

private:
    explicit Engine(OmniEngine *raw) noexcept : raw_(raw) {}
    OmniEngine *raw_ = nullptr;
};

}  // namespace omni

#endif  // OMNI_HPP
