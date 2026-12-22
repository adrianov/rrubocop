factory :foo do
  profile { association :profile }
  profile
  association :profile
  group_product_items_attributes { [{ product: create(:product), count: 3 }] }
  after(:build) do |foo|
    foo.profile = create(:profile)
  end
end
