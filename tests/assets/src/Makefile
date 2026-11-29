ASSETS_DIR := ../generated
RECURSIVE_DIR := $(ASSETS_DIR)/rec

CC := gcc
AS := as
LD := ld

.PHONY: all clean

all: \
	$(ASSETS_DIR)/hello \
	$(ASSETS_DIR)/hello.o \
	$(ASSETS_DIR)/libhello.so \
	$(ASSETS_DIR)/rwx \
	$(ASSETS_DIR)/hello_pie_partial_relro \
	$(RECURSIVE_DIR)/hello_nopie_full_relro \
	$(RECURSIVE_DIR)/hello_execstack \
	$(RECURSIVE_DIR)/hello_norelro \
	$(RECURSIVE_DIR)/not_elf.txt

$(ASSETS_DIR):
	mkdir -p $(ASSETS_DIR)

$(RECURSIVE_DIR): | $(ASSETS_DIR)
	mkdir -p $(RECURSIVE_DIR)

$(ASSETS_DIR)/hello: hello.c | $(ASSETS_DIR)
	$(CC) hello.c -no-pie -o $@

$(ASSETS_DIR)/hello.o: hello.c | $(ASSETS_DIR)
	$(CC) -c hello.c -o $@

$(ASSETS_DIR)/libhello.so: libhello.c | $(ASSETS_DIR)
	$(CC) -shared -fPIC libhello.c -o $@

$(ASSETS_DIR)/rwx: rwx.s | $(ASSETS_DIR)
	$(AS) rwx.s -o $(ASSETS_DIR)/rwx.o
	$(LD) -N $(ASSETS_DIR)/rwx.o -o $@
	rm -f $(ASSETS_DIR)/rwx.o

$(ASSETS_DIR)/hello_pie_partial_relro: hello.c | $(ASSETS_DIR)
	$(CC) hello.c -fPIE -pie -Wl,-z,relro,-z,lazy -o $@

$(RECURSIVE_DIR)/hello_nopie_full_relro: hello.c | $(RECURSIVE_DIR)
	$(CC) hello.c -no-pie -Wl,-z,relro,-z,now -o $@

$(RECURSIVE_DIR)/hello_execstack: hello.c | $(RECURSIVE_DIR)
	$(CC) hello.c -no-pie -Wl,-z,execstack -o $@

$(RECURSIVE_DIR)/hello_norelro: hello.c | $(RECURSIVE_DIR)
	$(CC) hello.c -no-pie -Wl,-z,norelro -o $@

$(RECURSIVE_DIR)/not_elf.txt: ../not_elf.txt | $(RECURSIVE_DIR)
	cp $< $@

clean:
	rm -f \
		$(ASSETS_DIR)/hello \
		$(ASSETS_DIR)/hello.o \
		$(ASSETS_DIR)/libhello.so \
		$(ASSETS_DIR)/rwx \
		$(ASSETS_DIR)/rwx.o \
		$(ASSETS_DIR)/hello_pie_partial_relro \
		$(RECURSIVE_DIR)/hello_nopie_full_relro \
		$(RECURSIVE_DIR)/hello_execstack \
		$(RECURSIVE_DIR)/hello_norelro \
		$(RECURSIVE_DIR)/not_elf.txt