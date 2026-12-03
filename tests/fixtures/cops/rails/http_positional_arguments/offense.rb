# rrubocop-filename: test/controllers/users_controller_test.rb
get :new, { user_id: 1 }
^^^^^^^^^^^^^^^^^^^^^^^^ Rails/HttpPositionalArguments: Use keyword arguments instead of positional arguments for http call: `get`.
