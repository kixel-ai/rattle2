// Calls the functions of pointers.mir with what is in pointers.txt, which has what Rattle's interpreter gave for the same MIR: the operator,
// the address before, the number, the address that the function returns, and the one that is there after it.

#include <inttypes.h>
#include <stdio.h>
#include <string.h>

#define FUNCTIONS(ONE) ONE(add) ONE(sub) ONE(and) ONE(or) ONE(xor) ONE(nand) ONE(min) ONE(max)
#define DECLARE(NAME) void *pointers_##NAME(void **at, uint64_t by);
FUNCTIONS(DECLARE)

int main(int count, char **words) {
  FILE *file = count == 2 ? fopen(words[1], "r") : NULL;
  if (file == NULL) return 1;
  char name[8];
  uint64_t before, by, returned, after;
  int lines = 0;
  while (fscanf(file, "%7s %" SCNu64 " %" SCNu64 " %" SCNu64 " %" SCNu64, name, &before, &by, &returned, &after) == 5) {
    void *it = (void *)before, *old = NULL;
    int is_known = 0;
#define CALL(NAME) \
  if (strcmp(name, #NAME) == 0) old = pointers_##NAME(&it, by), is_known = 1;
    FUNCTIONS(CALL)
    if (!is_known || (uint64_t)old != returned || (uint64_t)it != after) {
      printf("%s %" PRIu64 " %" PRIu64 " gives %" PRIu64 " and leaves %" PRIu64 "\n", name, before, by, (uint64_t)old, (uint64_t)it);
      return 2;
    }
    lines += 1;
  }
  if (!feof(file) || lines != 48) return 3;
  // It is still an address in the same memory.
  int numbers[4] = {1, 2, 3, 4};
  void *it = numbers;
  pointers_add(&it, 2 * sizeof(int));
  return *(int *)it == 3 ? 0 : 4;
}
