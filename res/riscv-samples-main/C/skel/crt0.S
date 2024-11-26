.global __stack_top
.global _start
.global main
.global sh_call
.global bkpt
        
_start:
        // Setup stack
        la sp, __stack_top

        // Zero bss before calling main
        la t0, __bss_start
	la t1, __bss_end
zero_bss_loop:
	sw zero, (t0)
	addi t0, t0, 4
	blt  t0, t1, zero_bss_loop
        
        // Call main
        jal main
end:
        j end

// make a semihosting call
sh_call:
        slli x0, x0, 0x1f
        ebreak
        srai x0, x0, 7         
        ret

        // Calls a breakpoint
bkpt:
        ebreak
        ret
