# frozen_string_literal: true

'string'.to_sym
^^^^^^^^^^^^^^^ Lint/SymbolConversion: Unnecessary symbol conversion; use `:string` instead.
'hyphenated-string'.to_sym
^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/SymbolConversion: Unnecessary symbol conversion; use `:"hyphenated-string"` instead.
:symbol.to_sym
^^^^^^^^^^^^^^ Lint/SymbolConversion: Unnecessary symbol conversion; use `:symbol` instead.
x = { 'a': 1, plain: 3 }
      ^^ Lint/SymbolConversion: Unnecessary symbol conversion; use `a:` instead.
:'plain'
^^^^^^^ Lint/SymbolConversion: Unnecessary symbol conversion; use `:plain` instead.
