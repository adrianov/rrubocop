User.find_by_name(name)
^^^^^^^^^^^^^^^^^^^^^^^ Rails/DynamicFindBy: Use `find_by` instead of dynamic `find_by_name`.

User.find_by_name_and_email(name, email)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/DynamicFindBy: Use `find_by` instead of dynamic `find_by_name_and_email`.

User.find_by_email!(email)
^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/DynamicFindBy: Use `find_by!` instead of dynamic `find_by_email!`.
