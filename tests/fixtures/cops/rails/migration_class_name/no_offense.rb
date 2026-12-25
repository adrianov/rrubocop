# rrubocop-filename: db/migrate/20220224111111_create_users.rb
class CreateUsers < ActiveRecord::Migration[7.0]
end

class Createusers < ActiveRecord::Migration[7.0]
end

class CreateUsers < ::ActiveRecord::Migration[7.0]
end

class Mismatch < Foo::ActiveRecord::Migration[7.0]
end

class Whatever < ApplicationRecord
end

class Foo < ActiveRecord::Migration
end

class Bar < Other::ActiveRecord::Migration[7.0]
end

class Baz < ActiveRecord::Migration[7]
end

module Admin
  class CreateUsers < ActiveRecord::Migration[7.0]
  end
end
