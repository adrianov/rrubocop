require 'foo'
require 'bar'
require 'foo'
^^^^^^^^^^^^^ Lint/DuplicateRequire: Duplicate `require` detected.
Kernel.require 'bar'
^^^^^^^^^^^^^^^^^^^^ Lint/DuplicateRequire: Duplicate `require` detected.
