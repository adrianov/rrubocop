Rails.root.join('db').join('schema.rb')
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/RootJoinChain: Use `Rails.root.join(...)` instead of chaining `#join` calls.
Rails.root.join('db').join(migrate).join('migration.rb')
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/RootJoinChain: Use `Rails.root.join(...)` instead of chaining `#join` calls.
Rails.public_path.join('path').join('file.pdf')
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/RootJoinChain: Use `Rails.public_path.join(...)` instead of chaining `#join` calls.
Rails.public_path.join('path').join(to).join('file.pdf')
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/RootJoinChain: Use `Rails.public_path.join(...)` instead of chaining `#join` calls.
