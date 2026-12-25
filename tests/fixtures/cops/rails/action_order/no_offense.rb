# rrubocop-filename: app/controllers/things_controller.rb
class OrderedController < ApplicationController
  def index; end
  def show; end
  def new; end
  def edit; end
  def create; end
  def update; end
  def destroy; end
  def custom_action; end
end

class HelpersController < ApplicationController
  def update; end
  def custom_action; end
  def destroy; end

  private

  def show; end

  public

  def new; end
end
