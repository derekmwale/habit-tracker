# Habit Tracker Frontend

A lightweight vanilla JavaScript frontend for the Habit Tracker REST API built with Rust/Axum.

## Features

- 🔐 **User Authentication** - Register and login with JWT tokens
- 📝 **Habit Management** - Create, edit, delete, and archive habits
- 📊 **Daily Logging** - Log habit completions, skips, and misses
- 🔥 **Streak Tracking** - Automatic streak calculation
- 📈 **Statistics** - Dashboard with completion rates and trends
- 🎨 **Clean UI** - Responsive design with modern styling
- ⚡ **Zero Dependencies** - Pure vanilla JavaScript, HTML, and CSS

## Tech Stack

- **Language**: Vanilla JavaScript (ES6 modules)
- **Styling**: CSS3 with responsive design
- **API**: Fetch API for HTTP requests
- **Storage**: LocalStorage for auth tokens
- **Build**: Static files (no build step required)

## Project Structure

```
frontend/
├── index.html           # Main HTML template with page definitions
├── styles.css           # Global styling
├── package.json         # Project metadata
├── .env.example         # Environment variables template
├── js/
│   ├── main.js          # App entry point and initialization
│   ├── api.js           # API client for backend communication
│   ├── auth.js          # Authentication page logic
│   ├── dashboard.js     # Dashboard and habits management
│   └── ui.js            # UI utilities and DOM helpers
└── README.md            # This file
```

## Getting Started

### Prerequisites

- Node.js 16+ (or Python 3.7+ if using Python's HTTP server)
- Running Habit Tracker backend API (see backend README)

### Installation

```bash
cd frontend

# Option 1: Use Node.js
npm install

# Option 2: No installation needed for vanilla JS
```

### Configuration

Create a `.env` file in the frontend directory:

```bash
cp .env.example .env
```

Edit `.env` to set the API URL:

```
VITE_API_URL=http://localhost:3000/api
```

For local development, the default is `http://localhost:3000/api`.

### Running the Development Server

**Option 1: Python HTTP Server** (easiest)
```bash
# Python 3
python3 -m http.server 5173

# Python 2
python -m SimpleHTTPServer 5173
```

**Option 2: Node.js HTTP Server**
```bash
npx http-server . -p 5173 -c-1
```

**Option 3: Live Server Extension** (VS Code)
Install the Live Server extension and open `index.html` with "Go Live"

Open `http://localhost:5173` in your browser.

## API Integration

### Authentication Flow

1. **Register**
   ```javascript
   POST /api/auth/register
   {
     "username": "john",
     "email": "john@example.com",
     "password": "secure_password"
   }
   ```

2. **Login**
   ```javascript
   POST /api/auth/login
   {
     "email": "john@example.com",
     "password": "secure_password"
   }
   ```
   Response includes JWT token stored in `localStorage`.

3. **Authenticated Requests**
   All subsequent requests include:
   ```
   Authorization: Bearer <token>
   ```

### Available Endpoints

See the backend `README.md` for complete API documentation.

Key endpoints used:
- `POST /api/auth/register` - Register new user
- `POST /api/auth/login` - Login user
- `GET /api/auth/profile/:user_id` - Get user profile
- `POST /api/users/:user_id/habits` - Create habit
- `GET /api/users/:user_id/habits` - List habits
- `PUT /api/users/:user_id/habits/:habit_id` - Update habit
- `DELETE /api/users/:user_id/habits/:habit_id` - Delete habit
- `POST /api/users/:user_id/habits/:habit_id/logs` - Log habit
- `GET /api/users/:user_id/habits/:habit_id/logs` - Get logs
- `GET /api/users/:user_id/statistics` - Get dashboard stats

## Usage

### Creating a Habit

1. Click "New Habit" button
2. Fill in habit details (name, frequency, etc.)
3. Click "Save Habit"

### Logging a Habit

1. Click "✓ Completed" or "⊘ Skipped" on habit card
2. Streak updates automatically
3. Statistics refresh in real-time

### Viewing Statistics

Dashboard shows:
- Total active habits
- Habits completed today
- Overall completion rate
- Active streaks

### Mobile Responsive

The frontend is fully responsive and works on:
- Desktop browsers
- Tablets
- Mobile phones

## CORS Configuration

**Development**: The frontend expects the backend to have CORS enabled for `localhost:5173`.

**Production**: Update `VITE_API_URL` to your production API URL.

### Adding CORS to Backend

If you see CORS errors, add this to your Rust backend's `main.rs`:

```rust
use tower_http::cors::CorsLayer;

let cors = CorsLayer::new()
    .allow_origin("http://localhost:5173".parse::<HeaderValue>().unwrap())
    .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
    .allow_headers(Any);

let app = Router::new()
    // ...routes...
    .layer(cors)
    .with_state(state);
```

## Error Handling

The frontend handles common errors:

- **401 Unauthorized** - Token expired, redirects to login
- **404 Not Found** - Habit or user not found
- **409 Conflict** - Email already exists (registration)
- **500 Server Error** - Backend error

Errors are displayed as toast notifications or inline error messages.

## Development Tips

### Adding Debug Logging

Edit `js/api.js` to see all API requests/responses:

```javascript
console.log('Request:', method, endpoint, data);
console.log('Response:', result);
```

### Modifying UI

- **HTML templates**: Edit `index.html`
- **Styling**: Edit `styles.css`
- **Logic**: Edit files in `js/` folder

### API Calls

All API calls go through the `ApiClient` class in `js/api.js`. Add new methods as needed:

```javascript
// In js/api.js
getSomething(userId) {
    return this.request('GET', `/users/${userId}/something`);
}

// In js/dashboard.js
const result = await api.getSomething(userId);
```

## Troubleshooting

### "Failed to bind to address" Backend Error

The backend can't start because port 3000 is in use:

```bash
# Kill existing process on port 3000
lsof -ti:3000 | xargs kill -9

# Or use different port
SERVER_PORT=3001 cargo run
```

### CORS Errors in Browser Console

The frontend can't reach the API. Check:
1. Backend is running
2. API URL is correct in `.env`
3. Backend has CORS enabled
4. Port is accessible

### Can't Login After Register

Token might be invalid. Clear browser storage:

```javascript
// In browser console
localStorage.clear();
location.reload();
```

## Deployment

### Static Hosting (Netlify, Vercel, GitHub Pages)

1. No build step needed
2. Deploy the entire `frontend/` folder
3. Update `VITE_API_URL` in JavaScript or add as environment variable

### Docker

```dockerfile
FROM nginx:alpine
COPY . /usr/share/nginx/html
EXPOSE 80
CMD ["nginx", "-g", "daemon off;"]
```

### Production Checklist

- [ ] Update API URL to production backend
- [ ] Enable HTTPS (CORS allows only https in production)
- [ ] Configure CSP headers
- [ ] Minify CSS/JS (optional)
- [ ] Set up error tracking/logging

## Future Enhancements

- [ ] Add PWA support for offline functionality
- [ ] Local IndexedDB caching
- [ ] Dark mode support
- [ ] Export habit data
- [ ] Calendar view for logs
- [ ] Goal progress tracking
- [ ] Social sharing features
- [ ] Habit recommendations

## Contributing

Feel free to fork, modify, and improve!

## License

MIT - See LICENSE file for details
