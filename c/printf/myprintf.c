#include "myprintf.h"
#include <stdarg.h>
#include <stdio.h>

static int print_string(const char* s)
{
  int count = 0;
  if (s == NULL)
    s = "(null)";

  while (*s) {
    putchar(*s++);
    count++;
  }

  return count;
}

static int print_unsigned(unsigned value, unsigned base)
{
  int count = 0;

  if (value >= base)
    count = print_unsigned(value / base, base);
    
  putchar("0123456789abcdef"[value % base]);
  return count + 1;
}

static int print_signed(int value)
{
  if (value < 0) {
    putchar('-');
    return 1 + print_unsigned(0u - (unsigned)value, 10);
  }

  return print_unsigned(value, 10);
}

int myprintf(const char *format, ...)
{
  va_list ap;
  int count = 0;
  va_start(ap, format);

  while (*format) {
    if (*format != '%') {
      putchar(*format++);
      count++;
      continue;
    }

    if (!*++format)
      break;

    switch (*format++) {
      case 'd':
        count += print_signed(va_arg(ap, int));
        break;

      case 'u':
        count += print_unsigned(va_arg(ap, unsigned), 10);
        break;

      case 'o':
        count += print_unsigned(va_arg(ap, unsigned), 8);
        break;

      case 'x':
        count += print_unsigned(va_arg(ap, unsigned), 16);
        break;

      case 'c':
        putchar(va_arg(ap, int));
        count++;
        break;

      case 's':
        count += print_string(va_arg(ap, const char *));
        break;

      case '%':
        putchar('%');
        count++;
        break;

      default:
        // unknown specifier
        break;
    }
  }

  va_end(ap);
  return count;
}
