// Hand-written RV32IMAC CIOS Montgomery multiply (Montgomery, 8x32-bit limbs).
// C ABI: a0=a, a1=b, a2=m(out of args after init), a3=out, a4=n0.
// Section placement is chosen by the wrapper in asm.rs: by default .text
// (flash); with the `highcode` feature .highcode, which qingke-rt copies into
// RAM. The QingKe V4A has no I-cache and executing ~1.6k unrolled instructions
// from flash at 80 MHz is dominated by flash wait states (~5x slower than RAM).
.global p256_mont_mul_asm
p256_mont_mul_asm:
    addi sp, sp, -48
    sw s2, 0(sp)
    sw s3, 4(sp)
    sw s4, 8(sp)
    sw s5, 12(sp)
    sw s6, 16(sp)
    sw s7, 20(sp)
    sw s8, 24(sp)
    sw s9, 28(sp)
    sw s10, 32(sp)
    sw s11, 36(sp)
    sw a3, 40(sp)
    mv s10, a0
    mv s11, a1
    mv a0, a2
    mv a1, a3
    mv a2, a4
    li s2, 0
    li s3, 0
    li s4, 0
    li s5, 0
    li s6, 0
    li s7, 0
    li s8, 0
    li s9, 0
    li a5, 0
    li a6, 0
    li a7, 0
    lw a3, 0(s10)
    li a5, 0
    lw t4, 0(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s2
    sltu t0, t5, s2
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s2, t5
    mv a5, t6
    lw t4, 4(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s3
    sltu t0, t5, s3
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s3, t5
    mv a5, t6
    lw t4, 8(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s4
    sltu t0, t5, s4
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s4, t5
    mv a5, t6
    lw t4, 12(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s5
    sltu t0, t5, s5
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s5, t5
    mv a5, t6
    lw t4, 16(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s6
    sltu t0, t5, s6
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s6, t5
    mv a5, t6
    lw t4, 20(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s7
    sltu t0, t5, s7
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s7, t5
    mv a5, t6
    lw t4, 24(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s8
    sltu t0, t5, s8
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s8, t5
    mv a5, t6
    lw t4, 28(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s9
    sltu t0, t5, s9
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s9, t5
    mv a5, t6
    add t0, a6, a5
    sltu t1, t0, a6
    mv a6, t0
    add a7, a7, t1
    mul a4, s2, a2
    lw t4, 0(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s2
    sltu t0, t5, s2
    add t6, t6, t0
    mv a5, t6
    lw t4, 4(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s3
    sltu t0, t5, s3
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s2, t5
    mv a5, t6
    lw t4, 8(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s4
    sltu t0, t5, s4
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s3, t5
    mv a5, t6
    lw t4, 12(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s5
    sltu t0, t5, s5
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s4, t5
    mv a5, t6
    lw t4, 16(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s6
    sltu t0, t5, s6
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s5, t5
    mv a5, t6
    lw t4, 20(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s7
    sltu t0, t5, s7
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s6, t5
    mv a5, t6
    lw t4, 24(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s8
    sltu t0, t5, s8
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s7, t5
    mv a5, t6
    lw t4, 28(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s9
    sltu t0, t5, s9
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s8, t5
    mv a5, t6
    add t0, a6, a5
    sltu t1, t0, a6
    mv s9, t0
    add a6, a7, t1
    li a7, 0
    lw a3, 4(s10)
    li a5, 0
    lw t4, 0(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s2
    sltu t0, t5, s2
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s2, t5
    mv a5, t6
    lw t4, 4(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s3
    sltu t0, t5, s3
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s3, t5
    mv a5, t6
    lw t4, 8(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s4
    sltu t0, t5, s4
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s4, t5
    mv a5, t6
    lw t4, 12(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s5
    sltu t0, t5, s5
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s5, t5
    mv a5, t6
    lw t4, 16(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s6
    sltu t0, t5, s6
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s6, t5
    mv a5, t6
    lw t4, 20(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s7
    sltu t0, t5, s7
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s7, t5
    mv a5, t6
    lw t4, 24(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s8
    sltu t0, t5, s8
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s8, t5
    mv a5, t6
    lw t4, 28(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s9
    sltu t0, t5, s9
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s9, t5
    mv a5, t6
    add t0, a6, a5
    sltu t1, t0, a6
    mv a6, t0
    add a7, a7, t1
    mul a4, s2, a2
    lw t4, 0(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s2
    sltu t0, t5, s2
    add t6, t6, t0
    mv a5, t6
    lw t4, 4(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s3
    sltu t0, t5, s3
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s2, t5
    mv a5, t6
    lw t4, 8(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s4
    sltu t0, t5, s4
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s3, t5
    mv a5, t6
    lw t4, 12(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s5
    sltu t0, t5, s5
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s4, t5
    mv a5, t6
    lw t4, 16(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s6
    sltu t0, t5, s6
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s5, t5
    mv a5, t6
    lw t4, 20(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s7
    sltu t0, t5, s7
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s6, t5
    mv a5, t6
    lw t4, 24(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s8
    sltu t0, t5, s8
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s7, t5
    mv a5, t6
    lw t4, 28(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s9
    sltu t0, t5, s9
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s8, t5
    mv a5, t6
    add t0, a6, a5
    sltu t1, t0, a6
    mv s9, t0
    add a6, a7, t1
    li a7, 0
    lw a3, 8(s10)
    li a5, 0
    lw t4, 0(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s2
    sltu t0, t5, s2
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s2, t5
    mv a5, t6
    lw t4, 4(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s3
    sltu t0, t5, s3
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s3, t5
    mv a5, t6
    lw t4, 8(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s4
    sltu t0, t5, s4
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s4, t5
    mv a5, t6
    lw t4, 12(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s5
    sltu t0, t5, s5
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s5, t5
    mv a5, t6
    lw t4, 16(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s6
    sltu t0, t5, s6
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s6, t5
    mv a5, t6
    lw t4, 20(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s7
    sltu t0, t5, s7
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s7, t5
    mv a5, t6
    lw t4, 24(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s8
    sltu t0, t5, s8
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s8, t5
    mv a5, t6
    lw t4, 28(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s9
    sltu t0, t5, s9
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s9, t5
    mv a5, t6
    add t0, a6, a5
    sltu t1, t0, a6
    mv a6, t0
    add a7, a7, t1
    mul a4, s2, a2
    lw t4, 0(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s2
    sltu t0, t5, s2
    add t6, t6, t0
    mv a5, t6
    lw t4, 4(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s3
    sltu t0, t5, s3
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s2, t5
    mv a5, t6
    lw t4, 8(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s4
    sltu t0, t5, s4
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s3, t5
    mv a5, t6
    lw t4, 12(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s5
    sltu t0, t5, s5
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s4, t5
    mv a5, t6
    lw t4, 16(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s6
    sltu t0, t5, s6
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s5, t5
    mv a5, t6
    lw t4, 20(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s7
    sltu t0, t5, s7
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s6, t5
    mv a5, t6
    lw t4, 24(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s8
    sltu t0, t5, s8
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s7, t5
    mv a5, t6
    lw t4, 28(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s9
    sltu t0, t5, s9
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s8, t5
    mv a5, t6
    add t0, a6, a5
    sltu t1, t0, a6
    mv s9, t0
    add a6, a7, t1
    li a7, 0
    lw a3, 12(s10)
    li a5, 0
    lw t4, 0(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s2
    sltu t0, t5, s2
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s2, t5
    mv a5, t6
    lw t4, 4(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s3
    sltu t0, t5, s3
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s3, t5
    mv a5, t6
    lw t4, 8(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s4
    sltu t0, t5, s4
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s4, t5
    mv a5, t6
    lw t4, 12(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s5
    sltu t0, t5, s5
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s5, t5
    mv a5, t6
    lw t4, 16(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s6
    sltu t0, t5, s6
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s6, t5
    mv a5, t6
    lw t4, 20(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s7
    sltu t0, t5, s7
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s7, t5
    mv a5, t6
    lw t4, 24(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s8
    sltu t0, t5, s8
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s8, t5
    mv a5, t6
    lw t4, 28(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s9
    sltu t0, t5, s9
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s9, t5
    mv a5, t6
    add t0, a6, a5
    sltu t1, t0, a6
    mv a6, t0
    add a7, a7, t1
    mul a4, s2, a2
    lw t4, 0(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s2
    sltu t0, t5, s2
    add t6, t6, t0
    mv a5, t6
    lw t4, 4(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s3
    sltu t0, t5, s3
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s2, t5
    mv a5, t6
    lw t4, 8(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s4
    sltu t0, t5, s4
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s3, t5
    mv a5, t6
    lw t4, 12(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s5
    sltu t0, t5, s5
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s4, t5
    mv a5, t6
    lw t4, 16(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s6
    sltu t0, t5, s6
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s5, t5
    mv a5, t6
    lw t4, 20(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s7
    sltu t0, t5, s7
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s6, t5
    mv a5, t6
    lw t4, 24(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s8
    sltu t0, t5, s8
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s7, t5
    mv a5, t6
    lw t4, 28(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s9
    sltu t0, t5, s9
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s8, t5
    mv a5, t6
    add t0, a6, a5
    sltu t1, t0, a6
    mv s9, t0
    add a6, a7, t1
    li a7, 0
    lw a3, 16(s10)
    li a5, 0
    lw t4, 0(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s2
    sltu t0, t5, s2
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s2, t5
    mv a5, t6
    lw t4, 4(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s3
    sltu t0, t5, s3
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s3, t5
    mv a5, t6
    lw t4, 8(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s4
    sltu t0, t5, s4
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s4, t5
    mv a5, t6
    lw t4, 12(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s5
    sltu t0, t5, s5
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s5, t5
    mv a5, t6
    lw t4, 16(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s6
    sltu t0, t5, s6
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s6, t5
    mv a5, t6
    lw t4, 20(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s7
    sltu t0, t5, s7
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s7, t5
    mv a5, t6
    lw t4, 24(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s8
    sltu t0, t5, s8
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s8, t5
    mv a5, t6
    lw t4, 28(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s9
    sltu t0, t5, s9
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s9, t5
    mv a5, t6
    add t0, a6, a5
    sltu t1, t0, a6
    mv a6, t0
    add a7, a7, t1
    mul a4, s2, a2
    lw t4, 0(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s2
    sltu t0, t5, s2
    add t6, t6, t0
    mv a5, t6
    lw t4, 4(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s3
    sltu t0, t5, s3
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s2, t5
    mv a5, t6
    lw t4, 8(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s4
    sltu t0, t5, s4
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s3, t5
    mv a5, t6
    lw t4, 12(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s5
    sltu t0, t5, s5
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s4, t5
    mv a5, t6
    lw t4, 16(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s6
    sltu t0, t5, s6
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s5, t5
    mv a5, t6
    lw t4, 20(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s7
    sltu t0, t5, s7
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s6, t5
    mv a5, t6
    lw t4, 24(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s8
    sltu t0, t5, s8
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s7, t5
    mv a5, t6
    lw t4, 28(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s9
    sltu t0, t5, s9
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s8, t5
    mv a5, t6
    add t0, a6, a5
    sltu t1, t0, a6
    mv s9, t0
    add a6, a7, t1
    li a7, 0
    lw a3, 20(s10)
    li a5, 0
    lw t4, 0(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s2
    sltu t0, t5, s2
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s2, t5
    mv a5, t6
    lw t4, 4(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s3
    sltu t0, t5, s3
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s3, t5
    mv a5, t6
    lw t4, 8(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s4
    sltu t0, t5, s4
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s4, t5
    mv a5, t6
    lw t4, 12(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s5
    sltu t0, t5, s5
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s5, t5
    mv a5, t6
    lw t4, 16(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s6
    sltu t0, t5, s6
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s6, t5
    mv a5, t6
    lw t4, 20(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s7
    sltu t0, t5, s7
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s7, t5
    mv a5, t6
    lw t4, 24(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s8
    sltu t0, t5, s8
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s8, t5
    mv a5, t6
    lw t4, 28(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s9
    sltu t0, t5, s9
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s9, t5
    mv a5, t6
    add t0, a6, a5
    sltu t1, t0, a6
    mv a6, t0
    add a7, a7, t1
    mul a4, s2, a2
    lw t4, 0(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s2
    sltu t0, t5, s2
    add t6, t6, t0
    mv a5, t6
    lw t4, 4(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s3
    sltu t0, t5, s3
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s2, t5
    mv a5, t6
    lw t4, 8(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s4
    sltu t0, t5, s4
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s3, t5
    mv a5, t6
    lw t4, 12(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s5
    sltu t0, t5, s5
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s4, t5
    mv a5, t6
    lw t4, 16(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s6
    sltu t0, t5, s6
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s5, t5
    mv a5, t6
    lw t4, 20(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s7
    sltu t0, t5, s7
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s6, t5
    mv a5, t6
    lw t4, 24(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s8
    sltu t0, t5, s8
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s7, t5
    mv a5, t6
    lw t4, 28(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s9
    sltu t0, t5, s9
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s8, t5
    mv a5, t6
    add t0, a6, a5
    sltu t1, t0, a6
    mv s9, t0
    add a6, a7, t1
    li a7, 0
    lw a3, 24(s10)
    li a5, 0
    lw t4, 0(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s2
    sltu t0, t5, s2
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s2, t5
    mv a5, t6
    lw t4, 4(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s3
    sltu t0, t5, s3
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s3, t5
    mv a5, t6
    lw t4, 8(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s4
    sltu t0, t5, s4
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s4, t5
    mv a5, t6
    lw t4, 12(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s5
    sltu t0, t5, s5
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s5, t5
    mv a5, t6
    lw t4, 16(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s6
    sltu t0, t5, s6
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s6, t5
    mv a5, t6
    lw t4, 20(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s7
    sltu t0, t5, s7
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s7, t5
    mv a5, t6
    lw t4, 24(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s8
    sltu t0, t5, s8
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s8, t5
    mv a5, t6
    lw t4, 28(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s9
    sltu t0, t5, s9
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s9, t5
    mv a5, t6
    add t0, a6, a5
    sltu t1, t0, a6
    mv a6, t0
    add a7, a7, t1
    mul a4, s2, a2
    lw t4, 0(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s2
    sltu t0, t5, s2
    add t6, t6, t0
    mv a5, t6
    lw t4, 4(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s3
    sltu t0, t5, s3
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s2, t5
    mv a5, t6
    lw t4, 8(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s4
    sltu t0, t5, s4
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s3, t5
    mv a5, t6
    lw t4, 12(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s5
    sltu t0, t5, s5
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s4, t5
    mv a5, t6
    lw t4, 16(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s6
    sltu t0, t5, s6
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s5, t5
    mv a5, t6
    lw t4, 20(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s7
    sltu t0, t5, s7
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s6, t5
    mv a5, t6
    lw t4, 24(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s8
    sltu t0, t5, s8
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s7, t5
    mv a5, t6
    lw t4, 28(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s9
    sltu t0, t5, s9
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s8, t5
    mv a5, t6
    add t0, a6, a5
    sltu t1, t0, a6
    mv s9, t0
    add a6, a7, t1
    li a7, 0
    lw a3, 28(s10)
    li a5, 0
    lw t4, 0(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s2
    sltu t0, t5, s2
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s2, t5
    mv a5, t6
    lw t4, 4(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s3
    sltu t0, t5, s3
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s3, t5
    mv a5, t6
    lw t4, 8(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s4
    sltu t0, t5, s4
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s4, t5
    mv a5, t6
    lw t4, 12(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s5
    sltu t0, t5, s5
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s5, t5
    mv a5, t6
    lw t4, 16(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s6
    sltu t0, t5, s6
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s6, t5
    mv a5, t6
    lw t4, 20(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s7
    sltu t0, t5, s7
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s7, t5
    mv a5, t6
    lw t4, 24(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s8
    sltu t0, t5, s8
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s8, t5
    mv a5, t6
    lw t4, 28(s11)
    mul t5, a3, t4
    mulhu t6, a3, t4
    add t5, t5, s9
    sltu t0, t5, s9
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s9, t5
    mv a5, t6
    add t0, a6, a5
    sltu t1, t0, a6
    mv a6, t0
    add a7, a7, t1
    mul a4, s2, a2
    lw t4, 0(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s2
    sltu t0, t5, s2
    add t6, t6, t0
    mv a5, t6
    lw t4, 4(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s3
    sltu t0, t5, s3
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s2, t5
    mv a5, t6
    lw t4, 8(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s4
    sltu t0, t5, s4
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s3, t5
    mv a5, t6
    lw t4, 12(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s5
    sltu t0, t5, s5
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s4, t5
    mv a5, t6
    lw t4, 16(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s6
    sltu t0, t5, s6
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s5, t5
    mv a5, t6
    lw t4, 20(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s7
    sltu t0, t5, s7
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s6, t5
    mv a5, t6
    lw t4, 24(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s8
    sltu t0, t5, s8
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s7, t5
    mv a5, t6
    lw t4, 28(a0)
    mul t5, a4, t4
    mulhu t6, a4, t4
    add t5, t5, s9
    sltu t0, t5, s9
    add t5, t5, a5
    sltu t1, t5, a5
    add t6, t6, t0
    add t6, t6, t1
    mv s8, t5
    mv a5, t6
    add t0, a6, a5
    sltu t1, t0, a6
    mv s9, t0
    add a6, a7, t1
    li a7, 0
    lw a1, 40(sp)
    li a5, 0
    lw t0, 0(a0)
    sub t1, s2, t0
    sltu t2, s2, t0
    sltu t3, t1, a5
    sub t1, t1, a5
    or a5, t2, t3
    sw t1, 0(a1)
    lw t0, 4(a0)
    sub t1, s3, t0
    sltu t2, s3, t0
    sltu t3, t1, a5
    sub t1, t1, a5
    or a5, t2, t3
    sw t1, 4(a1)
    lw t0, 8(a0)
    sub t1, s4, t0
    sltu t2, s4, t0
    sltu t3, t1, a5
    sub t1, t1, a5
    or a5, t2, t3
    sw t1, 8(a1)
    lw t0, 12(a0)
    sub t1, s5, t0
    sltu t2, s5, t0
    sltu t3, t1, a5
    sub t1, t1, a5
    or a5, t2, t3
    sw t1, 12(a1)
    lw t0, 16(a0)
    sub t1, s6, t0
    sltu t2, s6, t0
    sltu t3, t1, a5
    sub t1, t1, a5
    or a5, t2, t3
    sw t1, 16(a1)
    lw t0, 20(a0)
    sub t1, s7, t0
    sltu t2, s7, t0
    sltu t3, t1, a5
    sub t1, t1, a5
    or a5, t2, t3
    sw t1, 20(a1)
    lw t0, 24(a0)
    sub t1, s8, t0
    sltu t2, s8, t0
    sltu t3, t1, a5
    sub t1, t1, a5
    or a5, t2, t3
    sw t1, 24(a1)
    lw t0, 28(a0)
    sub t1, s9, t0
    sltu t2, s9, t0
    sltu t3, t1, a5
    sub t1, t1, a5
    or a5, t2, t3
    sw t1, 28(a1)
    bnez a6, 2f
    bnez a5, 1f
    j 2f
1:
    sw s2, 0(a1)
    sw s3, 4(a1)
    sw s4, 8(a1)
    sw s5, 12(a1)
    sw s6, 16(a1)
    sw s7, 20(a1)
    sw s8, 24(a1)
    sw s9, 28(a1)
2:
    lw s2, 0(sp)
    lw s3, 4(sp)
    lw s4, 8(sp)
    lw s5, 12(sp)
    lw s6, 16(sp)
    lw s7, 20(sp)
    lw s8, 24(sp)
    lw s9, 28(sp)
    lw s10, 32(sp)
    lw s11, 36(sp)
    addi sp, sp, 48
    ret
