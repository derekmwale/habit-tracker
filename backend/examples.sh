#!/bin/bash

# Habit Tracker API - Example Usage Script
# This script demonstrates how to interact with the Habit Tracker API

BASE_URL="http://127.0.0.1:3000"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${YELLOW}=== Habit Tracker API Examples ===${NC}\n"

# 1. Register a new user
echo -e "${GREEN}1. Registering a new user...${NC}"
REGISTER_RESPONSE=$(curl -s -X POST "$BASE_URL/api/auth/register" \
  -H "Content-Type: application/json" \
  -d '{
    "username": "john_doe",
    "email": "john@example.com",
    "password": "securepass123"
  }')

echo "Response: $REGISTER_RESPONSE"
USER_ID=$(echo $REGISTER_RESPONSE | grep -o '"id":"[^"]*' | head -1 | cut -d'"' -f4)
TOKEN=$(echo $REGISTER_RESPONSE | grep -o '"token":"[^"]*' | cut -d'"' -f4)

echo -e "User ID: $USER_ID"
echo -e "Token: ${TOKEN:0:20}...\n"

# 2. Login
echo -e "${GREEN}2. Logging in...${NC}"
LOGIN_RESPONSE=$(curl -s -X POST "$BASE_URL/api/auth/login" \
  -H "Content-Type: application/json" \
  -d '{
    "email": "john@example.com",
    "password": "securepass123"
  }')

echo "Response: $LOGIN_RESPONSE\n"

# 3. Get user profile
echo -e "${GREEN}3. Getting user profile...${NC}"
PROFILE_RESPONSE=$(curl -s -X GET "$BASE_URL/api/auth/profile/$USER_ID" \
  -H "Authorization: Bearer $TOKEN")

echo "Response: $PROFILE_RESPONSE\n"

# 4. Create a habit
echo -e "${GREEN}4. Creating a habit (Morning Exercise)...${NC}"
HABIT_RESPONSE=$(curl -s -X POST "$BASE_URL/api/users/$USER_ID/habits" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Morning Exercise",
    "description": "30 minutes of cardio",
    "category": "health",
    "frequency": "daily",
    "color": "#FF5733"
  }')

echo "Response: $HABIT_RESPONSE"
HABIT_ID=$(echo $HABIT_RESPONSE | grep -o '"id":"[^"]*' | head -1 | cut -d'"' -f4)
echo -e "Habit ID: $HABIT_ID\n"

# 5. Create another habit
echo -e "${GREEN}5. Creating another habit (Meditation)...${NC}"
HABIT_RESPONSE2=$(curl -s -X POST "$BASE_URL/api/users/$USER_ID/habits" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Meditation",
    "description": "10 minutes of mindfulness",
    "category": "mindfulness",
    "frequency": "daily",
    "color": "#33FF57"
  }')

echo "Response: $HABIT_RESPONSE2"
HABIT_ID2=$(echo $HABIT_RESPONSE2 | grep -o '"id":"[^"]*' | head -1 | cut -d'"' -f4)
echo -e "Habit ID: $HABIT_ID2\n"

# 6. Get all habits
echo -e "${GREEN}6. Getting all habits...${NC}"
HABITS_RESPONSE=$(curl -s -X GET "$BASE_URL/api/users/$USER_ID/habits")

echo "Response: $HABITS_RESPONSE\n"

# 7. Get a single habit
echo -e "${GREEN}7. Getting single habit...${NC}"
SINGLE_HABIT=$(curl -s -X GET "$BASE_URL/api/users/$USER_ID/habits/$HABIT_ID")

echo "Response: $SINGLE_HABIT\n"

# 8. Log habit completion for today
echo -e "${GREEN}8. Logging habit completion...${NC}"
TODAY=$(date +%Y-%m-%d)
LOG_RESPONSE=$(curl -s -X POST "$BASE_URL/api/users/$USER_ID/habits/$HABIT_ID/logs" \
  -H "Content-Type: application/json" \
  -d "{
    \"log_date\": \"$TODAY\",
    \"status\": \"completed\",
    \"notes\": \"Felt great today!\"
  }")

echo "Response: $LOG_RESPONSE"
LOG_ID=$(echo $LOG_RESPONSE | grep -o '"id":"[^"]*' | head -1 | cut -d'"' -f4)
echo -e "Log ID: $LOG_ID\n"

# 9. Get habit logs
echo -e "${GREEN}9. Getting habit logs (last 30 days)...${NC}"
LOGS_RESPONSE=$(curl -s -X GET "$BASE_URL/api/users/$USER_ID/habits/$HABIT_ID/logs")

echo "Response: $LOGS_RESPONSE\n"

# 10. Get streak information
echo -e "${GREEN}10. Getting streak information...${NC}"
STREAK_RESPONSE=$(curl -s -X GET "$BASE_URL/api/users/$USER_ID/habits/$HABIT_ID/streak")

echo "Response: $STREAK_RESPONSE\n"

# 11. Create a goal
echo -e "${GREEN}11. Creating a goal (7-day streak)...${NC}"
START_DATE=$(date +%Y-%m-%d)
END_DATE=$(date -d "+7 days" +%Y-%m-%d)
GOAL_RESPONSE=$(curl -s -X POST "$BASE_URL/api/users/$USER_ID/habits/$HABIT_ID/goals" \
  -H "Content-Type: application/json" \
  -d "{
    \"goal_type\": \"daily\",
    \"target_value\": 7,
    \"period_start\": \"$START_DATE\",
    \"period_end\": \"$END_DATE\"
  }")

echo "Response: $GOAL_RESPONSE"
GOAL_ID=$(echo $GOAL_RESPONSE | grep -o '"id":"[^"]*' | head -1 | cut -d'"' -f4)
echo -e "Goal ID: $GOAL_ID\n"

# 12. Get goals for habit
echo -e "${GREEN}12. Getting goals for habit...${NC}"
GOALS_RESPONSE=$(curl -s -X GET "$BASE_URL/api/users/$USER_ID/habits/$HABIT_ID/goals")

echo "Response: $GOALS_RESPONSE\n"

# 13. Get active user goals
echo -e "${GREEN}13. Getting all active goals...${NC}"
USER_GOALS=$(curl -s -X GET "$BASE_URL/api/users/$USER_ID/goals")

echo "Response: $USER_GOALS\n"

# 14. Get statistics
echo -e "${GREEN}14. Getting user statistics...${NC}"
STATS_RESPONSE=$(curl -s -X GET "$BASE_URL/api/users/$USER_ID/statistics")

echo "Response: $STATS_RESPONSE\n"

# 15. Get habit-specific statistics
echo -e "${GREEN}15. Getting habit-specific statistics...${NC}"
HABIT_STATS=$(curl -s -X GET "$BASE_URL/api/users/$USER_ID/habits/$HABIT_ID/statistics")

echo "Response: $HABIT_STATS\n"

# 16. Update a habit
echo -e "${GREEN}16. Updating a habit...${NC}"
UPDATE_RESPONSE=$(curl -s -X PUT "$BASE_URL/api/users/$USER_ID/habits/$HABIT_ID" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Morning Cardio",
    "frequency": "daily"
  }')

echo "Response: $UPDATE_RESPONSE\n"

# 17. Update a log entry
echo -e "${GREEN}17. Updating a log entry...${NC}"
UPDATE_LOG=$(curl -s -X PUT "$BASE_URL/api/users/$USER_ID/habits/$HABIT_ID/logs/$LOG_ID" \
  -H "Content-Type: application/json" \
  -d "{
    \"log_date\": \"$TODAY\",
    \"status\": \"completed\",
    \"notes\": \"Updated: Amazing workout today!\"
  }")

echo "Response: $UPDATE_LOG\n"

# 18. Archive a habit
echo -e "${GREEN}18. Archiving a habit...${NC}"
ARCHIVE_RESPONSE=$(curl -s -X POST "$BASE_URL/api/users/$USER_ID/habits/$HABIT_ID2/archive")

echo "Response Status: $(echo $ARCHIVE_RESPONSE | wc -c) bytes\n"

# 19. Health check
echo -e "${GREEN}19. Health check...${NC}"
HEALTH=$(curl -s -X GET "$BASE_URL/health")

echo "Response: $HEALTH\n"

echo -e "${YELLOW}=== Examples Complete ===${NC}"
