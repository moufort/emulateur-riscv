        .global _start
        
_start: 
	addi x1, x0, 100
	addi x2, x0, 200
	
	add x2, x1, x5
	
	lui  a1, %hi(message)
	addi a0, x0, 0x4
	
	slli x0, x0, 0x1f # a nop
	ebreak
	ecall
	srai x0, x0, 7    # another nop
	srli x0, x0, 7    # another nop

loop:
	j loop
	ret
	
.data
message:
.asciz "Hello world!"
