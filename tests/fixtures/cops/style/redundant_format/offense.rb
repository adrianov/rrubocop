format('%s', 'value')
^^^^^^^^^^^^^^^^^^^^^ Style/RedundantFormat: Use `'value'` directly instead of `format`.

sprintf('%d', 42)
^^^^^^^^^^^^^^^^^ Style/RedundantFormat: Use `'42'` directly instead of `sprintf`.

format('key: %s', 'value')
^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/RedundantFormat: Use `'key: value'` directly instead of `format`.

format('%05d', 42)
^^^^^^^^^^^^^^^^^^ Style/RedundantFormat: Use `'00042'` directly instead of `format`.

format('%.2f', 1.5)
^^^^^^^^^^^^^^^^^^^ Style/RedundantFormat: Use `'1.50'` directly instead of `format`.

format('x%<v>s', v: 'y')
^^^^^^^^^^^^^^^^^^^^^^^^ Style/RedundantFormat: Use `'xy'` directly instead of `format`.

format("it's %s", 'fine')
^^^^^^^^^^^^^^^^^^^^^^^^^ Style/RedundantFormat: Use `"it's fine"` directly instead of `format`.
