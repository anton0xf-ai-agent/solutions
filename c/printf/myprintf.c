#include "myprintf.h"
#include <stdarg.h>
#include <stddef.h>
#include <unistd.h>
#include <setjmp.h>
#include <errno.h>

#define BUF_SIZE 4096

struct out
{
  char buf[BUF_SIZE];
  size_t len;
  int count;
  jmp_buf env;
};

static void flush(struct out* o)
{
  size_t written = 0;
  while (written < o->len){
    ssize_t n = write(STDOUT_FILENO, o->buf + written, o->len - written);
    if (n < 0) {
      if (errno == EINTR) {
        continue;
      }
      longjmp(o->env, 1);
    }
    written += (size_t)n;
  }
  o->len = 0;
}

static void print_char(struct out* o, char c)
{
  if(o->len == BUF_SIZE) {
    flush(o);
  }
  o->buf[o->len++] = c;
  o->count++;
}

static void print_string(struct out* o, const char* s)
{
  if (s == NULL) {
    s = "(null)";
  }

  while (*s) {
    print_char(o, *s++);
  }
}

/* static int print_unsigned(unsigned value, unsigned base) */
/* { */
/*   int count = 0; */

/*   if (value >= base) */
/*     count = print_unsigned(value / base, base); */
    
/*   putchar("0123456789abcdef"[value % base]); */
/*   return count + 1; */
/* } */

/* static int print_signed(int value) */
/* { */
/*   if (value < 0) { */
/*     putchar('-'); */
/*     return 1 + print_unsigned(0u - (unsigned)value, 10); */
/*   } */

/*   return print_unsigned(value, 10); */
/* } */

int myprintf(const char* volatile format, ...)
{
  struct out o = { 0 };
  va_list ap;
  va_start(ap, format);

  if (setjmp(o.env) != 0) {
    va_end(ap);
    return -1;
  }

  while (*format) {
    if (*format != '%') {
      print_char(&o, *format++);
      continue;
    }

    if (!*++format)
      break;

    switch (*format++) {
      /* case 'd': */
      /*   count += print_signed(va_arg(ap, int)); */
      /*   break; */

      /* case 'u': */
      /*   count += print_unsigned(va_arg(ap, unsigned), 10); */
      /*   break; */

      /* case 'o': */
      /*   count += print_unsigned(va_arg(ap, unsigned), 8); */
      /*   break; */

      /* case 'x': */
      /*   count += print_unsigned(va_arg(ap, unsigned), 16); */
      /*   break; */

      case 'c':
        print_char(&o, va_arg(ap, int));
        break;

      case 's':
        print_string(&o, va_arg(ap, const char *));
        break;

      case '%':
        print_char(&o, '%');
        break;

      default:
        // unknown specifier
        break;
    }
  }
  flush(&o);
  va_end(ap);
  return 0;
}
