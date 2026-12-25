I18n.with_locale(:fr) do
  foo
end

I18n.with_locale(user.locale) do
  I18n.t('greeting')
end

locale = :fr

I18n.available_locales
I18n.locale
I18n.default_locale

other.locale = :fr
Foo::I18n.locale = :fr
