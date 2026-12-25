class User < ApplicationRecord
  self.ignored_columns += [:one]
  self.ignored_columns += [:two]
end

class Project < ApplicationRecord
  self.ignored_columns += %w[password_hash]
end

ignored_columns = [:one]
@ignored_columns = [:one]
foo += 1
