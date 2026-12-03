# rrubocop-filename: test/controllers/users_controller_test.rb
get :new, params: { user_id: 1 }
get :new
post :create, params: { name: 'x' }
