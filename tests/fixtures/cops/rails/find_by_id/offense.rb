User.where(id: id).take!
     ^^^^^^^^^^^^^^^^^^^ Rails/FindById: Use `find(id)` instead of `where(id: id).take!`.

User.find_by_id!(id)
     ^^^^^^^^^^^^^^^ Rails/FindById: Use `find(id)` instead of `find_by_id!(id)`.

User.find_by!(id: id)
     ^^^^^^^^^^^^^^^^ Rails/FindById: Use `find(id)` instead of `find_by!(id: id)`.

User&.where(id: id)&.take!
      ^^^^^^^^^^^^^^^^^^^^ Rails/FindById: Use `find(id)` instead of `where(id: id)&.take!`.

User&.find_by!(id: id)
      ^^^^^^^^^^^^^^^^ Rails/FindById: Use `find(id)` instead of `find_by!(id: id)`.

Comment.where(user_id: user_id).find_by!(id: id).destroy
                                ^^^^^^^^^^^^^^^^ Rails/FindById: Use `find(id)` instead of `find_by!(id: id)`.
