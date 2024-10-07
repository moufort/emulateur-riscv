.section .data
var1: .word 5
var2: .word 10
var3: .word 20
var4: .word 30

.section .text
.global _start

_start:
    # --- Arithmetic instructions ---
    add x1, x2, x3       # x1 = x2 + x3
    sub x4, x5, x6       # x4 = x5 - x6
    sll x7, x8, x9       # Logical left shift
    slt x10, x11, x12    # Set less than
    sltu x13, x14, x15   # Set less than unsigned
    xor x16, x17, x18    # Bitwise XOR
    srl x19, x20, x21    # Logical right shift
    sra x22, x23, x24    # Arithmetic right shift
    or x25, x26, x27     # Bitwise OR
    and x28, x29, x30    # Bitwise AND

    # --- Immediate arithmetic instructions ---
    addi x1, x2, 10      # x1 = x2 + 10
    slti x3, x4, 20      # Set less than immediate
    sltiu x5, x6, 30     # Set less than immediate unsigned
    xori x7, x8, 0xAA    # Bitwise XOR with immediate
    ori x9, x10, 0xFF    # Bitwise OR with immediate
    andi x11, x12, 0xFF  # Bitwise AND with immediate
    slli x13, x14, 2     # Logical left shift by immediate
    srli x15, x16, 2     # Logical right shift by immediate
    srai x17, x18, 2     # Arithmetic right shift by immediate

    # --- Load instructions ---
    lb x19, 0(x20)       # Load byte
    lh x21, 4(x22)       # Load halfword
    lw x23, 8(x24)       # Load word
    lbu x25, 12(x26)     # Load byte unsigned
    lhu x27, 16(x28)     # Load halfword unsigned

    # --- Store instructions ---
    sb x29, 0(x30)       # Store byte
    sh x1, 4(x2)         # Store halfword
    sw x3, 8(x4)         # Store word

    # --- Branch instructions ---
    beq x5, x6, equal_label     # Branch if equal
    bne x7, x8, not_equal_label # Branch if not equal
    blt x9, x10, less_label     # Branch if less than
    bge x11, x12, greater_equal_label # Branch if greater than or equal
    bltu x13, x14, unsigned_less_label # Branch if less than unsigned
    bgeu x15, x16, unsigned_greater_equal_label # Branch if greater than or equal unsigned

equal_label:
    jal x17, end_label     # Jump and link
    jalr x18, 0(x19)       # Jump and link register

not_equal_label:
    # --- Upper immediate instructions ---
    lui x20, 0x12345       # Load upper immediate
    auipc x21, 0x6789      # Add upper immediate to PC

less_label:
    # --- Environment call ---
    ecall                  # Environment call

end_label:
    nop                    # No operation, end of the program