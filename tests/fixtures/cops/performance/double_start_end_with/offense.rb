str.start_with?("a") || str.start_with?("b")
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/DoubleStartEndWith: Use `str.start_with?("a", "b")` instead of `str.start_with?("a") || str.start_with?("b")`.

suffix = "b"
str.end_with?("a") || str.end_with?(suffix)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/DoubleStartEndWith: Use `str.end_with?("a", suffix)` instead of `str.end_with?("a") || str.end_with?(suffix)`.

str.start_with?(a, "b") || str.start_with?("c", 1)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/DoubleStartEndWith: Use `str.start_with?(a, "b", "c", 1)` instead of `str.start_with?(a, "b") || str.start_with?("c", 1)`.

str&.start_with?("a") || str&.start_with?("b")
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/DoubleStartEndWith: Use `str&.start_with?("a", "b")` instead of `str&.start_with?("a") || str&.start_with?("b")`.

!str.start_with?("a") && !str.start_with?("b")
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/DoubleStartEndWith: Use `!str.start_with?("a", "b")` instead of `!str.start_with?("a") && !str.start_with?("b")`.

str.start_with?("a") or str.start_with?("b")
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/DoubleStartEndWith: Use `str.start_with?("a", "b")` instead of `str.start_with?("a") or str.start_with?("b")`.
