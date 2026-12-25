Rails.env.development? || Rails.env.test?
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/EnvLocal: Use `Rails.env.local?` instead.

!Rails.env.development? && !Rails.env.test?
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/EnvLocal: Use `!Rails.env.local?` instead.

Rails.env.test? || Rails.env.development?
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/EnvLocal: Use `Rails.env.local?` instead.

::Rails.env.development? || Rails.env.test?
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/EnvLocal: Use `Rails.env.local?` instead.

Rails.env.development? or Rails.env.test?
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/EnvLocal: Use `Rails.env.local?` instead.

!Rails.env.development? and !Rails.env.test?
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/EnvLocal: Use `!Rails.env.local?` instead.
