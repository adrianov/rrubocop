FactoryBot.define do
  factory :foo, class: Foo do
                       ^^^ FactoryBot/FactoryClassName: Pass 'Foo' string instead of `Foo` constant.
  end

  factory :bar, class: Foo::Bar, aliases: [:baz] do
                       ^^^^^^^^ FactoryBot/FactoryClassName: Pass 'Foo::Bar' string instead of `Foo::Bar` constant.
  end

  factory(:qux, class: ::Foo::Qux)
                       ^^^^^^^^^^ FactoryBot/FactoryClassName: Pass 'Foo::Qux' string instead of `Foo::Qux` constant.

  factory :rocket, :class => Rocket do
                             ^^^^^^ FactoryBot/FactoryClassName: Pass 'Rocket' string instead of `Rocket` constant.
  end

  factory :braced, { class: Braced }
                            ^^^^^^ FactoryBot/FactoryClassName: Pass 'Braced' string instead of `Braced` constant.
end
