# rrubocop-filename: test/controllers/things_controller_test.rb
class ThingsControllerTest < ActionController::TestCase
                             ^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/ActionControllerTestCase: Use `ActionDispatch::IntegrationTest` instead.
end

class NamespacedControllerTest < ::ActionController::TestCase
                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/ActionControllerTestCase: Use `ActionDispatch::IntegrationTest` instead.
end
