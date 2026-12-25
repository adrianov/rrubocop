# frozen_string_literal: true

config.dig(:server, :port)
config&.dig(:server)
config.dig(*keys)
config.dig(**options)
config.dig({ a: 1 })
config.fetch(:server, {})
config[:server]
