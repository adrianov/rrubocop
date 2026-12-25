I18n.t 'activerecord.errors.messages.record_invalid'
I18n.t :record_invalid, scope: 'activerecord.errors.messages'
I18n.t :record_invalid, scope: [:activerecord, :errors, some_variable]
I18n.t :title
I18n.translate :title, count: 2
t(:title, scope: some_scope)
I18n.t key_with_variable, scope: :fixed
I18n.t :title, scope: NOT_A_LITERAL
I18n.t :title, other: :value
I18n.t :title, scope: [:activerecord, some_variable]
