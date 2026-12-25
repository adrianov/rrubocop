(x & flags).positive?
^^^^^^^^^^^^^^^^^^^^^ Style/BitwisePredicate: Replace with `x.anybits?(flags)` for comparison with bit flags.
(x & flags) > 0
^^^^^^^^^^^^^^^ Style/BitwisePredicate: Replace with `x.anybits?(flags)` for comparison with bit flags.
(x & flags) >= 1
^^^^^^^^^^^^^^^^ Style/BitwisePredicate: Replace with `x.anybits?(flags)` for comparison with bit flags.
(x & flags) != 0
^^^^^^^^^^^^^^^^ Style/BitwisePredicate: Replace with `x.anybits?(flags)` for comparison with bit flags.
(x & flags) == flags
^^^^^^^^^^^^^^^^^^^^ Style/BitwisePredicate: Replace with `x.allbits?(flags)` for comparison with bit flags.
(x & flags).zero?
^^^^^^^^^^^^^^^^^ Style/BitwisePredicate: Replace with `x.nobits?(flags)` for comparison with bit flags.
(x & flags) == 0
^^^^^^^^^^^^^^^^ Style/BitwisePredicate: Replace with `x.nobits?(flags)` for comparison with bit flags.
