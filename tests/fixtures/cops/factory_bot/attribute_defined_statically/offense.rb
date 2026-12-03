FactoryBot.define do
  factory :post do
    user
    kind [:active, :rejected].sample
    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ FactoryBot/AttributeDefinedStatically: Use a block to declare attribute values.
    closed_at 1.day.from_now
    ^^^^^^^^^^^^^^^^^^^^^^^^ FactoryBot/AttributeDefinedStatically: Use a block to declare attribute values.
    count 1
    ^^^^^^^ FactoryBot/AttributeDefinedStatically: Use a block to declare attribute values.
    title(I18n.t('post.title'))
    ^^^^^^^^^^^^^^^^^^^^^^^^^^^ FactoryBot/AttributeDefinedStatically: Use a block to declare attribute values.
    meta(foo: 1)
    ^^^^^^^^^^^^ FactoryBot/AttributeDefinedStatically: Use a block to declare attribute values.
    tags a: 1, b: 2
    ^^^^^^^^^^^^^^^ FactoryBot/AttributeDefinedStatically: Use a block to declare attribute values.
    options({ a: 1 })
    ^^^^^^^^^^^^^^^^^ FactoryBot/AttributeDefinedStatically: Use a block to declare attribute values.
    self.name "x"
    ^^^^^^^^^^^^^ FactoryBot/AttributeDefinedStatically: Use a block to declare attribute values.
    after(:create) { |post| post.touch }

    trait :published do
      published_at Time.now
      ^^^^^^^^^^^^^^^^^^^^^ FactoryBot/AttributeDefinedStatically: Use a block to declare attribute values.
    end

    transient do
      rockets 1
      ^^^^^^^^^ FactoryBot/AttributeDefinedStatically: Use a block to declare attribute values.
    end
  end

  factory :comment do |f|
    f.body "text"
    ^^^^^^^^^^^^^ FactoryBot/AttributeDefinedStatically: Use a block to declare attribute values.
  end

  factory :single do
    status :open
    ^^^^^^^^^^^^ FactoryBot/AttributeDefinedStatically: Use a block to declare attribute values.
  end
end
