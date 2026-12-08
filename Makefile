ARCH_FLAGS = -march=rv64i -mabi=lp64

fib.bin: fib
	riscv64-unknown-elf-objcopy -O binary fib fib.bin

fib: fib.s Makefile
	riscv64-unknown-elf-gcc $(ARCH_FLAGS) -Wl,-Ttext=0x80000000,-e,main -nostdlib -o fib fib.s

fib.s: fib.c Makefile
	riscv64-unknown-elf-gcc $(ARCH_FLAGS) -S fib.c -o fib.s

clean:
	rm -f fib
	rm -f fib.bin
