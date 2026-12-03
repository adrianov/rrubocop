class UsersController < ApplicationController
  before_action :authenticate, only: :show

  def show
  end
end
