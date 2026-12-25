# rrubocop-filename: app/models/post.rb
class Post < ApplicationRecord
  def touch_errors
    errors[:name] << 'msg'
    ^^^^^^^^^^^^^^^^^^^^^^ Rails/DeprecatedActiveModelErrorsMethods: Avoid manipulating ActiveModel errors as hash directly.
    errors.messages[:name] << 'other'
    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/DeprecatedActiveModelErrorsMethods: Avoid manipulating ActiveModel errors as hash directly.
    errors[:name].clear
    ^^^^^^^^^^^^^^^^^^^ Rails/DeprecatedActiveModelErrorsMethods: Avoid manipulating ActiveModel errors as hash directly.
    errors.keys.include?(:attr)
    ^^^^^^^^^^^ Rails/DeprecatedActiveModelErrorsMethods: Avoid manipulating ActiveModel errors as hash directly.
    errors.values
    ^^^^^^^^^^^^^ Rails/DeprecatedActiveModelErrorsMethods: Avoid manipulating ActiveModel errors as hash directly.
    errors.to_h
    ^^^^^^^^^^^ Rails/DeprecatedActiveModelErrorsMethods: Avoid manipulating ActiveModel errors as hash directly.
    errors.details[:name] << 'x'
    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/DeprecatedActiveModelErrorsMethods: Avoid manipulating ActiveModel errors as hash directly.
    errors[:name] = []
    ^^^^^^^^^^^^^^^^^^ Rails/DeprecatedActiveModelErrorsMethods: Avoid manipulating ActiveModel errors as hash directly.
    errors.messages[:name] = []
    ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/DeprecatedActiveModelErrorsMethods: Avoid manipulating ActiveModel errors as hash directly.
  end
end
