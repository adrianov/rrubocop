def foo = true if bar
^^^^^^^^^^^^^^^^^^^^^ Style/AmbiguousEndlessMethodDefinition: Avoid using `if` statements with endless methods.
def foo = 1 unless bar
^^^^^^^^^^^^^^^^^^^^^^ Style/AmbiguousEndlessMethodDefinition: Avoid using `unless` statements with endless methods.
def foo = 1 while cond
^^^^^^^^^^^^^^^^^^^^^^ Style/AmbiguousEndlessMethodDefinition: Avoid using `while` statements with endless methods.
def foo = 1 until cond
^^^^^^^^^^^^^^^^^^^^^^ Style/AmbiguousEndlessMethodDefinition: Avoid using `until` statements with endless methods.
def foo = 1 and other
^^^^^^^^^^^^^^^^^^^^^ Style/AmbiguousEndlessMethodDefinition: Avoid using `and` statements with endless methods.
def foo = 1 or other
^^^^^^^^^^^^^^^^^^^^ Style/AmbiguousEndlessMethodDefinition: Avoid using `or` statements with endless methods.
