has_one :foo

has_one :foo, dependent: :nullify

has_many :foo, -> () { where(bar: true) }, inverse_of: false

has_one :foo, foreign_key: 'foo_id', inverse_of: :bar

has_one :foo, inverse_of: :bar, foreign_key: 'foo_id'

has_many :foo, -> { group 'x' }, dependent: :destroy, inverse_of: :baz

class Physician < ApplicationRecord
  has_many :appointments
  has_many :patients, -> () { where(bar: true) }, through: :appointments
end

class Picture < ApplicationRecord
  belongs_to :imageable, -> () { where(bar: true) }, polymorphic: true
end

class Person
  def define_association(**options)
    has_many :foo, conditions: -> { where(bar: true) }, **options
    has_many(:foo, -> { group 'x' }, dependent: :destroy, **options)
  end
end

class Person
  with_options inverse_of: false do
    has_one :foo, -> () { where(bar: true) }
  end
end

class Person
  with_options inverse_of: :bar do |assoc|
    assoc.belongs_to :foo, foreign_key: 'foo_id'
  end
end

class Book < ApplicationRecord
  with_options inverse_of: :book do
    with_helper do |helper|
      helper.define_assoc
      with_options foreign_key: 'book_id' do
        belongs_to :author
      end
    end
  end
end
