Rails.env == 'production'
^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/EnvironmentComparison: Favor `Rails.env.production?` over `Rails.env == 'production'`.

'production' == Rails.env
^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/EnvironmentComparison: Favor `Rails.env.production?` over `'production' == Rails.env`.

Rails.env != 'production'
^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/EnvironmentComparison: Favor `!Rails.env.production?` over `Rails.env != 'production'`.

Rails.env == :production
^^^^^^^^^^^^^^^^^^^^^^^^ Rails/EnvironmentComparison: Do not compare `Rails.env` with a symbol, it will always evaluate to `false`.
