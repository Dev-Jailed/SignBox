#ifndef SIGNBOX_AUTH_H
#define SIGNBOX_AUTH_H
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
int32_t sb_apple_signin(const char *apple_id, const char *password, const char *anisette_url, const char *storage_dir, char **out_json, char **out_error);
void sb_string_free(char *value);
#ifdef __cplusplus
}
#endif
#endif
