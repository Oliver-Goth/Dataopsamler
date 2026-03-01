"""Database session factory (placeholder).

Replace with actual async SQLAlchemy engine configuration
when connecting to PostgreSQL.
"""

# Example async engine setup (uncomment when ready):
#
# from sqlalchemy.ext.asyncio import create_async_engine, AsyncSession
# from sqlalchemy.orm import sessionmaker
# from app.core.config import settings
#
# engine = create_async_engine(settings.DATABASE_URL, echo=settings.DEBUG)
# async_session = sessionmaker(engine, class_=AsyncSession, expire_on_commit=False)
#
# async def get_db() -> AsyncSession:
#     async with async_session() as session:
#         yield session
