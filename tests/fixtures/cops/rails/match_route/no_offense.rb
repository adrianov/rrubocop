Rails.application.routes.draw do
  get 'photos/:id', to: 'photos#show'
  post 'photos', to: 'photos#create'
  match 'photos/:id', to: 'photos#show', via: [:get, :post]
  match 'photos/:id', to: 'photos#show', via: :all
  match 'photos/:id', to: 'photos#show', via: compute
end

match 'x', via: :get

scope path: '/' do
  match 'y', via: :get
end
