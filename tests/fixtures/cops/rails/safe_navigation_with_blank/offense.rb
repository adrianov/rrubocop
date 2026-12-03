do_something unless foo&.blank?
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/SafeNavigationWithBlank: Avoid calling `blank?` with the safe navigation operator in conditionals.

do_something unless foo&.bar&.blank?
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/SafeNavigationWithBlank: Avoid calling `blank?` with the safe navigation operator in conditionals.
