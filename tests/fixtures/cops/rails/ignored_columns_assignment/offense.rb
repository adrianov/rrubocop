class User < ApplicationRecord
  self.ignored_columns = [:one]
                       ^ Rails/IgnoredColumnsAssignment: Use `+=` instead of `=`.
end

class Thing < ApplicationRecord
  self.ignored_columns = %w[one two]
                       ^ Rails/IgnoredColumnsAssignment: Use `+=` instead of `=`.
end

class Account < ApplicationRecord
  ignored_columns = Account::DEFAULT
end

Foo.ignored_columns = [:x]
                    ^ Rails/IgnoredColumnsAssignment: Use `+=` instead of `=`.
