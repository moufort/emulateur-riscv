#include <stdint.h>
#include <stddef.h>
// A sample that implements CRC32 and use it on a bunch of data
#include "randdata.inc"

uint32_t crc32buf(char *buf, size_t len);
extern void bkpt(void);

volatile uint32_t *result = (uint32_t *)0x10000;

void main(void) {
    *result = crc32buf(_tmp_randfile, _tmp_randfile_len);
    // When the breakpoint triggers, the address 0x10000 should hold the value
    // 0x4752af29 which is the correct CRC32 of the included data
    // Stored in little endian, the bytes from 0x10000 should then be:
    /// 0x29 0xaf 0x52 0x47
    bkpt();
}
