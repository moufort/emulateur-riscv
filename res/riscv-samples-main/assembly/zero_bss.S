        .global _start
_start:  
	la t0, __bss_start
	la t1, __bss_end
loop:
	sw zero, (t0)
	addi t0, t0, 4
	blt  t0, t1, loop


.data        
__bss_start:
	.word 0xffffffff
	.word 0xffffffff
	.word 0xffffffff
__bss_end:
