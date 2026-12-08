# rrubocop-filename: app/models/user.rb
class User < ApplicationRecord
  after_touch :sync
  after_save :rename
  ^^^^^^^^^^^^^^^^^^ Rails/ActiveRecordCallbacksOrder: `after_save` is supposed to appear before `after_touch`.
end
