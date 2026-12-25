I18n.locale = :fr
^^^^^^^^^^^^^^^^^ Rails/I18nLocaleAssignment: Use `I18n.with_locale` with block instead of `I18n.locale=`.

::I18n.locale = :fr
^^^^^^^^^^^^^^^^^^^ Rails/I18nLocaleAssignment: Use `I18n.with_locale` with block instead of `I18n.locale=`.

def with_locale(locale)
  I18n.locale = locale
  ^^^^^^^^^^^^^^^^^^^^ Rails/I18nLocaleAssignment: Use `I18n.with_locale` with block instead of `I18n.locale=`.
  yield
end
