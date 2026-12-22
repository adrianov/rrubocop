# rrubocop-filename: spec/factories/posts.rb
FactoryBot.define do
  factory :post do
    sequence :id
    ^^^^^^^^^^^^ FactoryBot/IdSequence: Do not create a sequence for an id attribute
    sequence(:id, 1000)
    ^^^^^^^^^^^^^^^^^^^ FactoryBot/IdSequence: Do not create a sequence for an id attribute
  end
end
