something.map { |s| s.upcase }
              ^^^^^^^^^^^^^^^^ Style/SymbolProc: Pass `&:upcase` as an argument to `map` instead of a block.

something.map { _1.upcase }
              ^^^^^^^^^^^^^ Style/SymbolProc: Pass `&:upcase` as an argument to `map` instead of a block.

something.map { it.upcase }
              ^^^^^^^^^^^^^ Style/SymbolProc: Pass `&:upcase` as an argument to `map` instead of a block.
