ActiveRecord::Base.include(MyClass)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/ActiveSupportOnLoad: Use `ActiveSupport.on_load(:active_record) { include MyClass }` instead of `ActiveRecord::Base.include(MyClass)`.
ActionController::Base.prepend(Foo)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/ActiveSupportOnLoad: Use `ActiveSupport.on_load(:action_controller) { prepend Foo }` instead of `ActionController::Base.prepend(Foo)`.
ActionMailer::Base.extend(Bar)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/ActiveSupportOnLoad: Use `ActiveSupport.on_load(:action_mailer) { extend Bar }` instead of `ActionMailer::Base.extend(Bar)`.
ActiveSupport::TestCase.include(Foo)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/ActiveSupportOnLoad: Use `ActiveSupport.on_load(:active_support_test_case) { include Foo }` instead of `ActiveSupport::TestCase.include(Foo)`.
ActiveRecord::ConnectionAdapters::PostgreSQLAdapter.include(Pg)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/ActiveSupportOnLoad: Use `ActiveSupport.on_load(:active_record_postgresqladapter) { include Pg }` instead of `ActiveRecord::ConnectionAdapters::PostgreSQLAdapter.include(Pg)`.
::ActiveRecord::Base.include(Trackable)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/ActiveSupportOnLoad: Use `ActiveSupport.on_load(:active_record) { include Trackable }` instead of `::ActiveRecord::Base.include(Trackable)`.
ActionCable::Channel::Base.include(Mixin)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/ActiveSupportOnLoad: Use `ActiveSupport.on_load(:action_cable_channel) { include Mixin }` instead of `ActionCable::Channel::Base.include(Mixin)`.
