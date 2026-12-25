Rails.application.routes.draw do
  get '/users', '/other_path', to: 'users#index'
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/MultipleRoutePaths: Use separate routes instead of combining multiple route paths in a single route.
  get :a, :b, to: 'x'
  ^^^^^^^^^^^^^^^^^^^ Rails/MultipleRoutePaths: Use separate routes instead of combining multiple route paths in a single route.
  post '/users', '/other_path', to: 'users#index'
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/MultipleRoutePaths: Use separate routes instead of combining multiple route paths in a single route.
  get 'one', 'two'
  ^^^^^^^^^^^^^^^^ Rails/MultipleRoutePaths: Use separate routes instead of combining multiple route paths in a single route.
end
