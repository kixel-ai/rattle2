"""Bugs for `rattle/bugs.py` to plant in `h264_transform`. Most put one lane where another belongs."""

# crate: a file, what to replace, by what, what Rattle says of it (the function whose goal it can't prove, and the goal), and
# whose recorded inputs show it, if any do.
BUGS = {
    "h264_transform": [
        # The last two samples of a row change places.
        ("vectors.rt", "first.shuffle(second, [0, 1, 2, 3, 4, 5, 6, 7])", "first.shuffle(second, [0, 1, 2, 3, 4, 5, 7, 6])",
         "vectors-widened", "returns", None),
        # So do two rows of the prediction.
        ("vectors.rt", "widened(src[2], src[3]) - widened(pred[2], pred[3])", "widened(src[2], src[3]) - widened(pred[3], pred[2])",
         "vectors-differences", "returns-clause-is", None),
        # Two lanes of a butterfly.
        ("vectors.rt", "let even = sums.shuffle(differences, [0, 1, 2, 3, 8, 9, 10, 11]);\n    let odd = sums.shuffle(differences, [4, 5, 6, 7, 12, 13, 14, 15]);",
         "let even = sums.shuffle(differences, [0, 1, 2, 3, 9, 8, 10, 11]);\n    let odd = sums.shuffle(differences, [4, 5, 6, 7, 12, 13, 14, 15]);",
         "vectors-hadamard", "returns-clause-is", None),
        # The larger of two lanes that aren't a pair.
        ("vectors.rt", "[1, 3, 5, 7, 9, 11, 13, 15]", "[1, 3, 5, 7, 9, 11, 15, 13]", "vectors-satd", "returns", None),
        # The other half of a butterfly counts twice.
        ("vectors.rt", "[1, 1, 1, 1, 2, 2, 2, 2]", "[2, 2, 2, 2, 1, 1, 1, 1]", "vectors-core_transform", "returns-clause-is", None),
        # A column with its last two numbers swapped.
        ("vectors.rt", "[0, 4, 8, 12, 1, 5, 9, 13]", "[0, 4, 8, 12, 1, 5, 13, 9]", "vectors-transposed", "returns-clause-is", None),
        # The transform of the rows stays on its side.
        ("vectors.rt", "transposed(core_transform(transposed(columns)))", "core_transform(transposed(columns))",
         "vectors-forward", "returns", None),
        # Each level has the other sign.
        ("vectors.rt", ".select(-levels, levels)", ".select(levels, -levels)", "vectors-quantized", "returns", None),
        # The scan goes the other way over a diagonal.
        ("vectors.rt", "[0, 1, 4, 8, 5, 2, 3, 6]", "[0, 1, 4, 2, 5, 8, 3, 6]", "vectors-quant", "returns-clause-scan", None),
        # The scalar scan misses its last place.
        ("scalar.rt", "while i < 16 {", "while i < 15 {", "scalar-quant", "returns-clause-scan", None),
        # Reads a row past the end.
        ("blocks.rt", "stride > (samples.len() - 4) / 3", "stride > samples.len() / 3", "blocks-block", "copy_chunk_at-4-requires", None),
    ],
}

UNSEEN = []
