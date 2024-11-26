#include <stdint.h>

#include "md5.h"

#include "randdata.inc"

/// Provided in crt0.S to force a breakpoint in an emulator/debugger
extern void bkpt(void);

volatile uint8_t *md5 = (uint8_t*) 0x10000;

void main(void) {

    MD5Context ctx;
    md5Init(&ctx);
    md5Update(&ctx, (uint8_t *)_tmp_randfile, _tmp_randfile_len);
    md5Finalize(&ctx);

    for (int i = 0 ; i < 16 ; ++i) {
	md5[i] = ctx.digest[i];
    }

    // When the breakpoint triggers, the bytes starting at
    // address 0x10000 must be:
    //
    // 3e 21 bd 0c 3c 5b ab 93 27 c9 e8 a2 69 a3 29 70
    //
    // the valid md5sum of the data
    bkpt();
}
