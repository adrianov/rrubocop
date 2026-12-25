# frozen_string_literal: true

config.dig(:server)
^ Style/SingleArgumentDig: Use `config[:server]` instead of `config.dig(:server)`.
data.dig(key)
^ Style/SingleArgumentDig: Use `data[key]` instead of `data.dig(key)`.
users.dig(0)
^ Style/SingleArgumentDig: Use `users[0]` instead of `users.dig(0)`.
config.dig(:server) { }
^ Style/SingleArgumentDig: Use `config[:server]` instead of `config.dig(:server)`.
matrix.dig(1)
^ Style/SingleArgumentDig: Use `matrix[1]` instead of `matrix.dig(1)`.
