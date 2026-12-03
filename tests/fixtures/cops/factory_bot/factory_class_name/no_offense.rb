FactoryBot.define do
  factory :foo, class: 'Foo' do
  end

  factory :bar, class: "Foo::Bar" do
  end

  factory :hash, class: Hash do
  end

  factory :os, class: ::OpenStruct do
  end

  factory :dynamic, class: foo.constantize do
  end

  factory :plain do
  end

  factory :other, aliases: [:o] do
  end

  factory class: Foo do
  end

  factory :extra, :more, class: Foo do
  end

  create :user, class: Foo
end
