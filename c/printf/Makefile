# -*- Makefile -*-
CC = gcc
CFLAGS = -Wall -Wextra -std=c11 -O2

all: myprintf

myprintf: main.c myprintf.c myprintf.h
	$(CC) $(CFLAGS) main.c myprintf.c -o myprintf

clean:
	rm -f myprintf

run: myprintf
	./myprintf

.PHONY: all clean
