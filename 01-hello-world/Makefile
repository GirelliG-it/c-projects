CC = gcc
CFLAGS = -Wall -Wextra -Wpedantic -g

TARGETS = hello

all: $(TARGETS)

hello: src/hello.c
	$(CC) $(CFLAGS) src/hello.c -o hello

clean:
	rm -f $(TARGETS)

.PHONY: all clean
