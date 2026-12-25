# frozen_string_literal: true

config.fetch(:key, 'default')
config.fetch(:key) { compute_default }
config.fetch(:key) { "tpl #{x}" }
Rails.cache.fetch(:key) { compute }
CONST = { a: 1 }
CONST.fetch(:a) { DEFAULT }

def custom(key, default)
  params.fetch(key) { default }
end
