/*
 * omni.h - C ABI v1 of the Omni ASCII Engine (library: omni_ffi).
 *
 * Single source of truth for foreign callers (the C++ wrapper omni.hpp and
 * the Python ctypes package). Mirrors crates/omni-ffi/src/lib.rs; ADR 0006.
 *
 * Rules for every function:
 *  - Returns an omni_status; OMNI_OK (0) is success. On failure the calling
 *    thread's last error message is set (omni_last_error_message); success
 *    leaves it unchanged.
 *  - Never unwinds: a Rust panic is caught and returned as OMNI_E_PANIC.
 *  - Null pointers are reported as OMNI_E_NULL, never dereferenced.
 *  - Output buffers take an explicit capacity. When it is too small the
 *    function returns OMNI_E_BUFFER_TOO_SMALL, reports the required size
 *    through needed/written and writes nothing else. A NULL buffer with
 *    capacity 0 is a size query.
 *  - Strings in are NUL-terminated UTF-8. Frame text out is printable ASCII
 *    plus '\n', without NUL.
 *  - An OmniEngine* is owned by the caller from a successful load until
 *    omni_engine_destroy (NULL-safe). One thread at a time per engine;
 *    different engines may be used on different threads.
 */
#ifndef OMNI_H
#define OMNI_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Compare with omni_abi_version() at run time. */
#define OMNI_ABI_VERSION 1u

typedef int32_t omni_status;
#define OMNI_OK                 0  /* success */
#define OMNI_E_NULL             1  /* a required pointer was null */
#define OMNI_E_INVALID_ARG      2  /* non-finite, out of range, bad UTF-8, not controllable */
#define OMNI_E_SCENE            3  /* scene failed to parse, validate or build */
#define OMNI_E_IO               4  /* a file could not be read */
#define OMNI_E_BUFFER_TOO_SMALL 5  /* required size was reported, nothing written */
#define OMNI_E_NOT_FOUND        6  /* object or light index does not exist */
#define OMNI_E_PANIC            7  /* Rust panic caught at the boundary */
#define OMNI_E_UNIMPLEMENTED   99  /* reserved; no v1 function returns it */

/* Opaque engine: one loaded scene, its simulation, camera and last frame. */
typedef struct OmniEngine OmniEngine;

/* One character cell, 16 bytes, row-major in a frame. */
typedef struct OmniCell {
    uint8_t glyph;     /* printable ASCII, ' ' = empty */
    uint8_t fg[3];     /* foreground r, g, b */
    uint8_t bg[3];     /* background r, g, b */
    uint8_t reserved;  /* always 0 */
    uint32_t object;   /* object id shown, UINT32_MAX for none */
    float depth;       /* depth along camera forward, +inf for empty cells */
} OmniCell;

#if defined(__cplusplus)
static_assert(sizeof(OmniCell) == 16, "OmniCell must be 16 bytes");
#elif defined(__STDC_VERSION__) && __STDC_VERSION__ >= 201112L
_Static_assert(sizeof(OmniCell) == 16, "OmniCell must be 16 bytes");
#endif

/* ABI version of the loaded library (OMNI_ABI_VERSION). */
uint32_t omni_abi_version(void);

/* ---- ABI v1 revision 1 (ADR 0007), additive: no v1 call changes. ----
 * Check omni_abi_revision() >= 1 before calling the functions below; a
 * library older than revision 1 does not export them. */
#define OMNI_ABI_REVISION 1u

/* Entity pose: bottom centre of the collision box and heading about +Z in
 * radians (0 = asset +X along world +X). 16 bytes. */
typedef struct OmniPose {
    float x;
    float y;
    float z;
    float yaw;
} OmniPose;

#if defined(__cplusplus)
static_assert(sizeof(OmniPose) == 16, "OmniPose must be 16 bytes");
#elif defined(__STDC_VERSION__) && __STDC_VERSION__ >= 201112L
_Static_assert(sizeof(OmniPose) == 16, "OmniPose must be 16 bytes");
#endif

/* Additive revision of ABI v1 (OMNI_ABI_REVISION). */
uint32_t omni_abi_revision(void);

/* Static name of a status, e.g. "OMNI_E_SCENE"; "OMNI_E_UNKNOWN" for unknown
 * codes. Never NULL, never free it. */
const char *omni_status_name(omni_status status);

/* Copies this thread's last error message (UTF-8, NUL-terminated, "" before
 * any failure) into buf. *needed = bytes including the NUL. Never changes
 * the stored message. */
omni_status omni_last_error_message(char *buf, size_t len, size_t *needed);

/* Loads a scene file (v1/v2, resolving its "uses" asset libraries relative
 * to the file). On success *out is a new engine; on failure *out = NULL.
 * The start frame is already rendered. */
omni_status omni_engine_load_scene_path(const char *path, OmniEngine **out);

/* Loads a scene from len bytes of UTF-8 JSON ("uses" is not resolved). */
omni_status omni_engine_load_scene_json(const uint8_t *json, size_t len, OmniEngine **out);

/* Destroys an engine. NULL is a no-op. Do not use the handle afterwards. */
void omni_engine_destroy(OmniEngine *engine);

/* Advances the simulation by `steps` fixed ticks (1/60 s each). */
omni_status omni_engine_step(OmniEngine *engine, uint32_t steps);

/* *out = number of steps taken since load. */
omni_status omni_engine_tick(const OmniEngine *engine, uint64_t *out);

/* Move direction (world axes, normalised; 0 = stop) of controlled entity
 * `object` (= index in the scene's entities array); applies next step. */
omni_status omni_engine_set_input(OmniEngine *engine, uint32_t object, float x, float y, float z);

/* Revision 1: target pose of driven entity `object` (scene motion type
 * "driven"); from the next step it turns toward `yaw` and moves toward
 * (x, y, z) within its scene speed and turn-rate limits. Not driven or
 * non-finite: OMNI_E_INVALID_ARG; unknown object: OMNI_E_NOT_FOUND. */
omni_status omni_engine_set_pose_target(OmniEngine *engine, uint32_t object, float x, float y,
                                        float z, float yaw);

/* Revision 1: moves light `index` to world (x, y, z); other fields kept.
 * Mounted light or non-finite: OMNI_E_INVALID_ARG; unknown: OMNI_E_NOT_FOUND. */
omni_status omni_engine_light_set_pos(OmniEngine *engine, uint32_t index, float x, float y,
                                      float z);

/* Revision 1: *out = current pose of any entity. Unknown: OMNI_E_NOT_FOUND. */
omni_status omni_engine_entity_pose(const OmniEngine *engine, uint32_t object, OmniPose *out);

/* Pans by character cells (dy positive = screen down). */
omni_status omni_engine_camera_pan(OmniEngine *engine, float dx_cells, float dy_cells);

/* Multiplies zoom by factor > 0, clamped to the core limits. */
omni_status omni_engine_camera_zoom(OmniEngine *engine, float factor);

/* Restores the scene's start camera. */
omni_status omni_engine_camera_reset(OmniEngine *engine);

/* *out = number of point lights (index = position in the scene's lights). */
omni_status omni_engine_light_count(const OmniEngine *engine, uint32_t *out);

/* Switches light `index` on (enabled != 0) or off and sets its intensity
 * (0..16); other light fields keep their scene values. */
omni_status omni_engine_light_set(OmniEngine *engine, uint32_t index, uint8_t enabled, float intensity);

/* Renders the current state into the engine's frame. */
omni_status omni_engine_render(OmniEngine *engine);

/* Frame grid size in cells. */
omni_status omni_engine_frame_size(const OmniEngine *engine, uint16_t *width, uint16_t *height);

/* Copies the last rendered frame (width*height cells, row-major) into out
 * (capacity len cells); *written = width*height, also when too small. */
omni_status omni_engine_frame_read_cells(const OmniEngine *engine, OmniCell *out, size_t len, size_t *written);

/* Copies the last frame as text: each row followed by '\n', no NUL;
 * same bytes as CharacterFrame::to_text. *needed = byte count. */
omni_status omni_engine_frame_read_text(const OmniEngine *engine, uint8_t *buf, size_t len, size_t *needed);

#ifdef __cplusplus
} /* extern "C" */
#endif

#endif /* OMNI_H */
