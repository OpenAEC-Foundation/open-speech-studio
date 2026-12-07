#include "speech_studio.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>
int main(void) {
 const char *request="{\"method\":\"normalize\",\"text\":\"OpenAC met i tee. it blijft it.\"}";
 assert(speech_studio_abi_version()==1);
 char *result=speech_studio_call((const uint8_t *)request,strlen(request));
 assert(result && strstr(result,"OpenAEC met IT. it blijft it."));
 puts(result); speech_studio_free(result); speech_studio_free(NULL);
 return 0;
}
