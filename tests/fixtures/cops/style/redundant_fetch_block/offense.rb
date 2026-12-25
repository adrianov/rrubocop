# frozen_string_literal: true

config.fetch(:key) { nil }
       ^^^^^^^^^^^^^^^^^^^ Style/RedundantFetchBlock: Use `fetch(:key, nil)` instead of `fetch(:key) { nil }`.

config.fetch(:key) { 'default' }
       ^^^^^^^^^^^^^^^^^^^^^^^^ Style/RedundantFetchBlock: Use `fetch(:key, 'default')` instead of `fetch(:key) { 'default' }`.

config.fetch(:key) do
       ^^^^^^^^^^^^^^ Style/RedundantFetchBlock: Use `fetch(:key, 42)` instead of `fetch(:key) { 42 }`.
  42
end

config.fetch(:key) {}
       ^^^^^^^^^^^^^ Style/RedundantFetchBlock: Use `fetch(:key, nil)` instead of `fetch(:key) {}`.
