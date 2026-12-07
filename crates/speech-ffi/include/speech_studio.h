#ifndef OPEN_SPEECH_STUDIO_H
#define OPEN_SPEECH_STUDIO_H
#include <stddef.h>
#include <stdint.h>
#ifdef _WIN32
#define SPEECH_STUDIO_API __declspec(dllimport)
#else
#define SPEECH_STUDIO_API
#endif
#ifdef __cplusplus
extern "C" {
#endif
SPEECH_STUDIO_API uint32_t speech_studio_abi_version(void);
/* ABI 1. Synchronous, stateless UTF-8 JSON requests (maximum 44 MiB).
 * request must contain length valid readable bytes. It need not end in NUL.
 * Returns an owned NUL-terminated JSON envelope: {ok,result} or {ok:false,error}.
 * The library never retains the request. Release each result exactly once
 * through speech_studio_free, using this same library, before unloading it.
 * Speech inference admits one worker; concurrent inference returns a busy error.
 * This in-process SDK uses the caller's filesystem permissions. Its path API
 * is not a network security boundary; use the authenticated server for clients.
 */
SPEECH_STUDIO_API char *speech_studio_call(const uint8_t *request, size_t length);
SPEECH_STUDIO_API void speech_studio_free(char *result);
#ifdef __cplusplus
}
#endif
#endif
