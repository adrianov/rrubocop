!array.include?(2)
^^^^^^^^^^^^^^^^^^ Rails/NegateInclude: Use `.exclude?` and remove the negation part.

!hash.include?(:key)
^^^^^^^^^^^^^^^^^^^^ Rails/NegateInclude: Use `.exclude?` and remove the negation part.

!users.include?(current_user)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/NegateInclude: Use `.exclude?` and remove the negation part.

!user.admin? && !users.include?(current_user)
                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/NegateInclude: Use `.exclude?` and remove the negation part.

valid unless !list.include?(item)
             ^^^^^^^^^^^^^^^^^^^^ Rails/NegateInclude: Use `.exclude?` and remove the negation part.
