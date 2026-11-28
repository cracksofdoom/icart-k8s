package main

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"html/template"
	"io"
	"net/http"
	"net/mail"
	"os"
	"strconv"
	"strings"
	"time"

	"github.com/google/uuid"
	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
	gomail "github.com/wneessen/go-mail"
)

type messageData struct {
	OrderID     uuid.UUID `json:"order_id"`
	Email       string    `json:"email"`
	Phone       string    `json:"phone"`
	AmountMinor int64     `json:"amount_minor"`
	Currency    string    `json:"currency"`
}

type sender struct {
	smtpHost, smtpUser, smtpPassword, smtpFrom string
	smtpPort                                   int
	smsURL, smsUser, smsPassword, smsSender    string
	http                                       *http.Client
}

func newSender() sender {
	port, _ := strconv.Atoi(os.Getenv("SMTP_PORT"))
	if port == 0 {
		port = 587
	}
	url := os.Getenv("SMS_API_URL")
	if url == "" {
		url = "https://www.egosms.co/api/v1/json/"
	}
	return sender{smtpHost: os.Getenv("SMTP_HOST"), smtpPort: port, smtpUser: os.Getenv("SMTP_USERNAME"), smtpPassword: os.Getenv("SMTP_PASSWORD"), smtpFrom: os.Getenv("SMTP_FROM"), smsURL: url, smsUser: os.Getenv("SMS_USERNAME"), smsPassword: os.Getenv("SMS_PASSWORD"), smsSender: os.Getenv("SMS_SENDER_ID"), http: &http.Client{Timeout: 10 * time.Second}}
}

func content(eventType string, data messageData) (string, string, string, error) {
	if data.OrderID == uuid.Nil {
		return "", "", "", errors.New("notification missing order ID")
	}
	var title, body string
	switch eventType {
	case "order.order.confirmed.v1":
		title, body = "Order confirmed", "Your order {{.}} has been confirmed."
	case "order.order.cancelled.v1":
		title, body = "Order cancelled", "Your order {{.}} was cancelled."
	case "order.order.failed.v1":
		title, body = "Order could not be completed", "Your order {{.}} could not be completed."
	case "payment.payment.failed.v1":
		title, body = "Payment failed", "Payment for order {{.}} failed. Please check your payment method."
	default:
		return "", "", "", fmt.Errorf("unsupported notification event: %s", eventType)
	}
	t, err := template.New("message").Parse(body)
	if err != nil {
		return "", "", "", err
	}
	var rendered bytes.Buffer
	if err := t.Execute(&rendered, data.OrderID.String()); err != nil {
		return "", "", "", err
	}
	return title, rendered.String(), rendered.String(), nil
}

func (s sender) email(ctx context.Context, recipient, subject, body string) error {
	if s.smtpHost == "" || s.smtpFrom == "" {
		return errors.New("SMTP_HOST and SMTP_FROM must be configured")
	}
	if _, err := mail.ParseAddress(recipient); err != nil {
		return fmt.Errorf("invalid email address: %w", err)
	}
	msg := gomail.NewMsg()
	if err := msg.From(s.smtpFrom); err != nil {
		return err
	}
	if err := msg.To(recipient); err != nil {
		return err
	}
	msg.Subject(subject)
	msg.SetBodyString(gomail.TypeTextPlain, body)
	options := []gomail.Option{gomail.WithPort(s.smtpPort), gomail.WithTimeout(10 * time.Second)}
	if s.smtpPort == 465 {
		options = append(options, gomail.WithSSL())
	} else {
		options = append(options, gomail.WithTLSPortPolicy(gomail.TLSMandatory))
	}
	if s.smtpUser != "" || s.smtpPassword != "" {
		if s.smtpUser == "" || s.smtpPassword == "" {
			return errors.New("SMTP credentials incomplete")
		}
		options = append(options, gomail.WithSMTPAuth(gomail.SMTPAuthPlain), gomail.WithUsername(s.smtpUser), gomail.WithPassword(s.smtpPassword))
	}
	client, err := gomail.NewClient(s.smtpHost, options...)
	if err != nil {
		return err
	}
	return client.DialAndSendWithContext(ctx, msg)
}

func normalizedPhone(raw string) (string, error) {
	digits := strings.Map(func(r rune) rune {
		if r >= '0' && r <= '9' {
			return r
		}
		return -1
	}, raw)
	digits = strings.TrimPrefix(digits, "00")
	if strings.HasPrefix(digits, "2560") {
		digits = "256" + digits[4:]
	} else if strings.HasPrefix(digits, "0") {
		digits = "256" + digits[1:]
	} else if !strings.HasPrefix(digits, "256") {
		digits = "256" + digits
	}
	if len(digits) != 12 || !strings.HasPrefix(digits, "256") {
		return "", errors.New("invalid Ugandan mobile number")
	}
	return digits, nil
}

func (s sender) sms(ctx context.Context, recipient, body string) error {
	if s.smsUser == "" || s.smsPassword == "" || s.smsSender == "" {
		return errors.New("EgoSMS credentials must be configured")
	}
	if !strings.HasPrefix(s.smsURL, "https://") && !strings.HasPrefix(s.smsURL, "http://127.0.0.1:") && !strings.HasPrefix(s.smsURL, "http://localhost:") {
		return errors.New("SMS_API_URL must use HTTPS")
	}
	phone, err := normalizedPhone(recipient)
	if err != nil {
		return err
	}
	payload, err := json.Marshal(map[string]any{"method": "SendSms", "userdata": map[string]string{"username": s.smsUser, "password": s.smsPassword}, "msgdata": []map[string]string{{"number": phone, "message": body, "senderid": s.smsSender, "priority": "1"}}})
	if err != nil {
		return err
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, s.smsURL, bytes.NewReader(payload))
	if err != nil {
		return err
	}
	req.Header.Set("Content-Type", "application/json")
	res, err := s.http.Do(req)
	if err != nil {
		return err
	}
	defer res.Body.Close()
	bodyBytes, err := io.ReadAll(io.LimitReader(res.Body, 16<<10))
	if err != nil {
		return err
	}
	if res.StatusCode < 200 || res.StatusCode >= 300 {
		return fmt.Errorf("EgoSMS HTTP %d", res.StatusCode)
	}
	var answer struct {
		Status  string `json:"Status"`
		Message string `json:"Message"`
	}
	if err := json.Unmarshal(bodyBytes, &answer); err != nil {
		return err
	}
	if answer.Status != "OK" {
		return fmt.Errorf("EgoSMS rejected message: %s", answer.Message)
	}
	return nil
}

func deliver(ctx context.Context, pool *pgxpool.Pool, transport sender, payload []byte, attempt int) error {
	var event envelope
	if err := json.Unmarshal(payload, &event); err != nil {
		return err
	}
	if event.EventID == uuid.Nil || len(event.Data) == 0 {
		return errors.New("invalid event envelope")
	}
	var data messageData
	if err := json.Unmarshal(event.Data, &data); err != nil {
		return err
	}
	title, emailBody, smsBody, err := content(event.EventType, data)
	if err != nil {
		return err
	}
	var deliveryError error
	for _, channel := range []struct {
		name, recipient string
		send            func() error
	}{
		{"email", data.Email, func() error { return transport.email(ctx, data.Email, title, emailBody) }},
		{"sms", data.Phone, func() error { return transport.sms(ctx, data.Phone, smsBody) }},
	} {
		var status string
		err := pool.QueryRow(ctx, "SELECT status FROM deliveries WHERE event_id=$1 AND channel=$2", event.EventID, channel.name).Scan(&status)
		if err != nil && !errors.Is(err, pgx.ErrNoRows) {
			return err
		}
		if status == "SENT" || status == "SKIPPED" {
			continue
		}
		if channel.recipient == "" {
			_, err = pool.Exec(ctx, "INSERT INTO deliveries(event_id,event_type,channel,status,attempt_count,payload) VALUES($1,$2,$3,'SKIPPED',$4,$5) ON CONFLICT(event_id,channel) DO NOTHING", event.EventID, event.EventType, channel.name, attempt, payload)
			if err != nil {
				return err
			}
			continue
		}
		if err := channel.send(); err != nil {
			if deliveryError == nil {
				deliveryError = fmt.Errorf("%s delivery: %w", channel.name, err)
			}
			continue
		}
		_, err = pool.Exec(ctx, "INSERT INTO deliveries(event_id,event_type,channel,status,attempt_count,payload) VALUES($1,$2,$3,'SENT',$4,$5) ON CONFLICT(event_id,channel) DO UPDATE SET status='SENT',attempt_count=$4,updated_at=now()", event.EventID, event.EventType, channel.name, attempt, payload)
		if err != nil {
			return err
		}
	}
	return deliveryError
}
