add-addi.bin: add-addi.s Makefile
	riscv64-unknown-elf-gcc -march=rv64i -mabi=lp64 -Wl,-Ttext=0x0,-e,0x0 -nostdlib -o add-addi add-addi.s
	riscv64-unknown-elf-objcopy -O binary add-addi add-addi.bin

clean:
	rm -f add-addi
	rm -f add-addi.bin
