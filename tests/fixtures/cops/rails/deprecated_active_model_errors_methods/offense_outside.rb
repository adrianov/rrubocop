def audit(user)
  user.errors[:name] << 'msg'
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/DeprecatedActiveModelErrorsMethods: Avoid manipulating ActiveModel errors as hash directly.
  user.errors.messages[:name] << 'other'
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/DeprecatedActiveModelErrorsMethods: Avoid manipulating ActiveModel errors as hash directly.
  user.errors[:name].clear
  ^^^^^^^^^^^^^^^^^^^^^^^^ Rails/DeprecatedActiveModelErrorsMethods: Avoid manipulating ActiveModel errors as hash directly.
  user.errors.keys.include?(:attr)
  ^^^^^^^^^^^^^^^^ Rails/DeprecatedActiveModelErrorsMethods: Avoid manipulating ActiveModel errors as hash directly.
  user.errors.values
  ^^^^^^^^^^^^^^^^^^ Rails/DeprecatedActiveModelErrorsMethods: Avoid manipulating ActiveModel errors as hash directly.
  @user.errors[:name].clear
  ^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/DeprecatedActiveModelErrorsMethods: Avoid manipulating ActiveModel errors as hash directly.
end

def safe(user)
  user.errors.add(:name, 'msg')
  local = user.errors
  local[:name] << 'kept'
end
