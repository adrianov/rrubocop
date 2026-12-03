FactoryBot.define do
  factory :post do
    user
    kind { [:active, :rejected].sample }
    closed_at { 1.day.from_now }
    count { 1 }
    title { I18n.t('post.title') }
    meta { { foo: 1 } }
    association :author
    association :editor, factory: :user
    reviewer factory: :user
    sequence(:email) { |n| "person#{n}@example.com" }
    sequence :slug
    initialize_with { new(title) }
    skip_create
    to_create { |instance| instance.save! }
    add_attribute(:legacy) { 1 }
    after(:create) { |post| post.touch }
    before :create do |post|
      post.touch
    end
    callback(:after_build) { |post| post.touch }
    published_flag(&:present?)
    other.thing 1
    FactoryBot.attributes_for :user

    trait :published do
      published_at { Time.now }
    end

    transient do
      rockets { 1 }
    end
  end

  factory :comment do |f|
    f.body { "text" }
    g.body "text"
  end

  factory :plain do
    name
  end

  factory :empty do
  end

  factory :call_only do
    name.upcase
  end

  user = create(:user)
  log "x"
end

things = [1, 2]
things.each do
  record 1
end
