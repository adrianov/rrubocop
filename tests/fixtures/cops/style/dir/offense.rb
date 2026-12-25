path = File.expand_path(File.dirname(__FILE__))
       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/Dir: Use `__dir__` to get an absolute path to the current file's directory.
path = File.dirname(File.realpath(__FILE__))
       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/Dir: Use `__dir__` to get an absolute path to the current file's directory.
x = ::File.expand_path(File.dirname(__FILE__))
    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/Dir: Use `__dir__` to get an absolute path to the current file's directory.
