Rails.application.routes.draw do
  get '/users', to: 'users#index'
  get ['a', 'b'], to: 'x'
  get 'a' => 'b'
  get 'a' => 'b', 'c' => 'd'
  resources :users
  put '/users', to: 'users#update'
  get :users, controller: :users
end
