"""Application settings loaded from environment variables."""

from pydantic_settings import BaseSettings


class Settings(BaseSettings):
    """Application configuration.

    All values can be overridden via environment variables or a .env file.
    """

    # Application
    APP_NAME: str = "IoT Platform API"
    DEBUG: bool = False

    # Security
    SECRET_KEY: str = "CHANGE-ME-IN-PRODUCTION"
    API_KEY: str = "CHANGE-ME-IN-PRODUCTION"
    ACCESS_TOKEN_EXPIRE_MINUTES: int = 60
    ALGORITHM: str = "HS256"

    # Database
    DATABASE_URL: str = "postgresql+asyncpg://iot_user:iot_password@localhost:5432/iot_platform"

    # CORS
    CORS_ORIGINS: list[str] = ["http://localhost:3000", "http://localhost:8000"]

    class Config:
        env_file = ".env"
        case_sensitive = True
        extra = "ignore"


settings = Settings()
