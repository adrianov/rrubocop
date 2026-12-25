x.fetch(key, default_value) { block_value }
             ^^^^^^^^^^^^^ Lint/UselessDefaultValueArgument: Block supersedes default value argument.
x.fetch(key, {}) { block_value }
             ^^ Lint/UselessDefaultValueArgument: Block supersedes default value argument.
Array.new(size, default_value) { block_value }
                ^^^^^^^^^^^^^ Lint/UselessDefaultValueArgument: Block supersedes default value argument.
::Array.new(size, default_value) { block_value }
                  ^^^^^^^^^^^^^ Lint/UselessDefaultValueArgument: Block supersedes default value argument.
x&.fetch(key, default_value) { block_value }
              ^^^^^^^^^^^^^ Lint/UselessDefaultValueArgument: Block supersedes default value argument.
x.fetch(key, 'default') do |arg|
             ^^^^^^^^^^ Lint/UselessDefaultValueArgument: Block supersedes default value argument.
  arg
end
