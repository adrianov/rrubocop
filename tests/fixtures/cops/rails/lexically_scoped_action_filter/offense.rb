class UsersController < ApplicationController
  before_action :authenticate, only: :show
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/LexicallyScopedActionFilter: `show` is not explicitly defined on the class.

  def index
  end
end
