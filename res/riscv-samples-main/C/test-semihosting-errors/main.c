#include <stdint.h>

/// Provided in crt0.S to make a semihosting call
extern uint32_t sh_call(uint32_t operation, uint32_t parameter);

void main(void) {
    // Do an unsupported semihosting call
    sh_call(0x40, 0);
}
