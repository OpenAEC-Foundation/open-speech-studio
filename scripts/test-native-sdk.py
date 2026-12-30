"""Load the actual platform DLL/shared library and verify the exported C ABI."""
import ctypes
import json
import pathlib
import platform
import sys

folder = pathlib.Path(sys.argv[1]).resolve()
name = {"Windows": "speech_studio.dll", "Darwin": "libspeech_studio.dylib"}.get(platform.system(), "libspeech_studio.so")
library = ctypes.CDLL(str(folder / name))
library.speech_studio_call.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
library.speech_studio_call.restype = ctypes.c_void_p
library.speech_studio_free.argtypes = [ctypes.c_void_p]
library.speech_studio_free.restype = None
library.speech_studio_abi_version.restype = ctypes.c_uint32
assert library.speech_studio_abi_version() == 1
payload = json.dumps({"method": "normalize", "text": "OpenAC met i tee; it blijft it. Hé!"}, ensure_ascii=False).encode()
buffer = ctypes.create_string_buffer(payload)
result = library.speech_studio_call(buffer, len(payload))
assert result
try:
    data = json.loads(ctypes.string_at(result).decode())
    assert data["ok"] and data["result"]["text"] == "OpenAEC met IT; it blijft it. Hé!", data
finally:
    library.speech_studio_free(result)
library.speech_studio_free(None)
print("Native SDK ABI 1 passed:", name)
