        .global _start
        
_start: 
	addi x1, x0, 100
	addi x2, x0, 200
	
        // Pointer to string to display
	lui  a1, %hi(message)
        // SYS_WRITE0 call
	addi a0, x0, 0x4
	
        // Semihosting call to display string
	slli x0, x0, 0x1f # a nop
	ebreak
	srai x0, x0, 7    # another nop

loop:
	j loop
	ret
	
.data
message:
.asciz "Hello world!"
