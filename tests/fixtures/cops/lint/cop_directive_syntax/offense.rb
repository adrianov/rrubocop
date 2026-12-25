# rubocop:disable Layout/LineLength Style/Encoding
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/CopDirectiveSyntax: Malformed directive comment detected. Cop names must be separated by commas. Comment in the directive must start with `--`.
# rubocop:disable
^^^^^^^^^^^^^^^^^ Lint/CopDirectiveSyntax: Malformed directive comment detected. The cop name is missing.
# rubocop:disable Layout/LineLength # rubocop:disable Style/Encoding
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/CopDirectiveSyntax: Malformed directive comment detected. Cop names must be separated by commas. Comment in the directive must start with `--`.
# rubocop:wrongmode Layout/LineLength
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/CopDirectiveSyntax: Malformed directive comment detected. The mode name must be one of `enable`, `disable`, or `todo`.
# rubocop:todo
^^^^^^^^^^^^^^ Lint/CopDirectiveSyntax: Malformed directive comment detected. The cop name is missing.
# rubocop:
^^^^^^^^^^ Lint/CopDirectiveSyntax: Malformed directive comment detected. The mode name is missing.
# rubocop:seek Foo/Bar
^^^^^^^^^^^^^^^^^^^^^^ Lint/CopDirectiveSyntax: Malformed directive comment detected. The mode name must be one of `enable`, `disable`, or `todo`.
# rubocop:disable Layout/LineLength,
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/CopDirectiveSyntax: Malformed directive comment detected. Cop names must be separated by commas. Comment in the directive must start with `--`.
# rubocop:disable 123
^^^^^^^^^^^^^^^^^^^^^ Lint/CopDirectiveSyntax: Malformed directive comment detected. Cop names must be separated by commas. Comment in the directive must start with `--`.
