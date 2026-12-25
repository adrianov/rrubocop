Rails.env.local?
Rails.env.development?
Rails.env.test?
Rails.env.development? || Rails.env.staging?
Rails.env.test? || Rails.env.production?
Rails.env.development? && Rails.env.test?
foo.development? || foo.test?
Foo::Rails.env.development? || Foo::Rails.env.test?
!Rails.env.development? || Rails.env.test?
Rails.env.development? && !Rails.env.test?
