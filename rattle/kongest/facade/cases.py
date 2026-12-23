"""Prints the inputs of `kongest_cases`, each as a line of hexadecimal: a path, and then what happens on it."""

import random

SEED = 1
random.seed(SEED)

# Most steps send and acknowledge, which are the bytes whose lowest five bits are at least 12.
events = list(range(12))
for case in range(180):
    flags = case % 8
    head = [flags, random.randrange(256), random.choice([0, 0, 252, random.randrange(256)]), random.choice([0, 5, 20, 100, 255])]
    head += [random.randrange(256), random.choice([12, 12, 0, 255]), random.choice([1, 8, 40, 255]), random.randrange(256)]
    steps = []
    # Some have nothing but events, and others a long time without any.
    share = [0.0, 0.05, 0.2, 0.6][case // 8 % 4]
    for _ in range(random.choice([10, 40, 80])):
        low = random.choice(events) if random.random() < share else random.randrange(12, 32)
        steps.append(random.randrange(8) * 32 + low)
    print(bytes(head + steps).hex())
