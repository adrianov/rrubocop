class Person
  has_one :foo, -> () { where(bar: true) }
  ^^^^^^^ Rails/InverseOf: Specify an `:inverse_of` option.

  has_many :foo, lambda { where(bar: true) }
  ^^^^^^^^ Rails/InverseOf: Specify an `:inverse_of` option.

  has_many :foo, -> () { where(bar: true) }, inverse_of: nil
  ^^^^^^^^ Rails/InverseOf: You specified `inverse_of: nil`, you probably meant to use `inverse_of: false`.

  def define_association(**options)
    has_many :foo, -> () { where(bar: true) }, inverse_of: nil, **options
    ^^^^^^^^ Rails/InverseOf: You specified `inverse_of: nil`, you probably meant to use `inverse_of: false`.
  end

  belongs_to :foo, foreign_key: 'foo_id'
  ^^^^^^^^^^ Rails/InverseOf: Specify an `:inverse_of` option.

  has_many :foo, dependent: :destroy, foreign_key: 'foo_id'
  ^^^^^^^^ Rails/InverseOf: Specify an `:inverse_of` option.

  has_many :foo, conditions: -> { where(bar: true) }
  ^^^^^^^^ Rails/InverseOf: Specify an `:inverse_of` option.

  has_many :foo, -> { group 'x' }, dependent: :destroy
  ^^^^^^^^ Rails/InverseOf: Specify an `:inverse_of` option.

  has_many :pictures, as: :imageable
  ^^^^^^^^ Rails/InverseOf: Specify an `:inverse_of` option.

  has_many :archived_images, -> { archived }, as: :attachable, dependent: :destroy, class_name: 'Image'
  ^^^^^^^^ Rails/InverseOf: Specify an `:inverse_of` option.
end

class Person
  with_options foreign_key: 'foo_id' do
    has_one :foo
    ^^^^^^^ Rails/InverseOf: Specify an `:inverse_of` option.
  end
end

class Person
  with_options inverse_of: :bar do |_assoc|
    belongs_to :foo, -> () { where(baz: true) }
    ^^^^^^^^^^ Rails/InverseOf: Specify an `:inverse_of` option.
  end
end

class Person
  with_options foreign_key: 'foo_id' do |assoc|
    assoc.belongs_to :foo, -> () { where(baz: true) }
          ^^^^^^^^^^ Rails/InverseOf: Specify an `:inverse_of` option.
  end
end
