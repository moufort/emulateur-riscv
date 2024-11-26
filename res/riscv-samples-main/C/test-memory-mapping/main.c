#include <stdint.h>

/// Provided in crt0.S to make a semihosting call
extern uint32_t sh_call(uint32_t operation, uint32_t parameter);

volatile char * second_bank = (char*) 0x20000000;


void main(void) {
    sh_call(0x4, (uint32_t) "Testing memory bank access\n");

    // Write a string in the second memory bank
    second_bank[0] = 'a';
    second_bank[1] = 'b';
    second_bank[2] = '\n';
    second_bank[3] = '\0';

    // display it
    sh_call(0x4, (uint32_t) second_bank);

    // This call tries to write at a non mapped address
    // and will generate a fault if applicable
    second_bank[-4] = 10;
}
