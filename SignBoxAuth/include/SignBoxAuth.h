#ifndef SIGNBOX_AUTH_H
#define SIGNBOX_AUTH_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

typedef int32_t (*SbTwoFactorCallback)(
    void *ctx,
    const char *request_json,
    char *out_buf,
    size_t buf_len
);

// Authenticate an Apple ID, handle 2FA through the callback, and return the
// Apple ID plus available developer teams as JSON.
// Return codes: 0 success, 1 authentication/input error, 2 panic/invalid output pointers.
// The caller must free out_json/out_error with sb_string_free().
int32_t sb_apple_signin(
    const char *apple_id,
    const char *password,
    const char *anisette_url,
    const char *storage_dir,
    SbTwoFactorCallback twofa_cb,
    void *ctx,
    char **out_json,
    char **out_error
);

void sb_string_free(char *value);

#ifdef __cplusplus
}
#endif
#endif
