/* c_smoke.c - omni.h compiled as C11: load, step, render, read text, destroy.
 *   c_smoke <path/to/spatial-test.json> */
#include "omni.h"

#include <stdio.h>
#include <stdlib.h>

int main(int argc, char **argv) {
    OmniEngine *engine = NULL;
    size_t needed = 0;
    uint8_t *text;
    if (argc != 2 || omni_abi_version() != OMNI_ABI_VERSION) {
        return 2;
    }
    if (omni_engine_load_scene_path(argv[1], &engine) != OMNI_OK) {
        char msg[512];
        omni_last_error_message(msg, sizeof msg, &needed);
        fprintf(stderr, "load failed: %s\n", msg);
        return 1;
    }
    if (omni_engine_step(engine, 10) != OMNI_OK || omni_engine_render(engine) != OMNI_OK ||
        omni_engine_frame_read_text(engine, NULL, 0, &needed) != OMNI_E_BUFFER_TOO_SMALL) {
        omni_engine_destroy(engine);
        return 1;
    }
    text = malloc(needed);
    if (text == NULL ||
        omni_engine_frame_read_text(engine, text, needed, &needed) != OMNI_OK) {
        free(text);
        omni_engine_destroy(engine);
        return 1;
    }
    printf("c_smoke: %zu text bytes, first row: %.40s\n", needed, (const char *)text);
    free(text);
    omni_engine_destroy(engine);
    omni_engine_destroy(NULL);
    return 0;
}
