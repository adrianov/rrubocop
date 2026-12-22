# rrubocop-filename: spec/factories/posts.rb
FactoryBot.define do
  factory :post do
    sequence :something_else
  end
  sequence(id)
  sequence
  foo.sequence(:id)
end
