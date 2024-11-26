#include <stdint.h>

/// Provided in crt0.S to make a semihosting call
extern uint32_t sh_call(uint32_t operation, uint32_t parameter);

/// Provided in crt0.S to force a breakpoint in an emulator/debugger
extern void bkpt(void);

void main(void) {
    // Your code here
    sh_call(0x4, (uint32_t) "Hello world\n");
    bkpt();
}
